"""Uncertain scalar inputs for the ancillary functions, through the C `_propagate` exports.

A plain call never reaches this module's logic: the wrapper checks the number arguments first and
looks for `nominal` and `std_dev` only after one of them is not a plain number. Correlations,
warnings and availability come from C; the result is built with the arithmetic of the caller's
own number class: value + sum(g[i] * (x[i] - x[i].nominal)).
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable, Sequence
from functools import wraps

from ._errors import InvalidInputError, NoValueError
from ._functions import build
from ._native import LIB, TYPES, ctype

_NUMBER = (int, float)
_EXACT_CRIT = {"pressure": "p_crit", "liquid_density": "rho_crit", "vapor_density": "rho_crit"}
_STATUS = {7: InvalidInputError, 8: InvalidInputError, 9: NoValueError}


def _measured_out(floating: type) -> type:
    """Return the frozen C layout rm_measured_out (or the f32 form): value, std_dev, note."""
    members = [("value", floating), ("std_dev", floating), ("note", ct.c_int32)]
    return type("measured_out", (ct.Structure,), {"_fields_": members})


LIB.rm_helmholtz_note_text.restype = ct.c_char_p
LIB.rm_helmholtz_note_text.argtypes = [ct.c_int32]


class NearLimitWarning(UserWarning):
    """A measured input sits at an input limit or at a corner of the function."""


class _Detail:
    """The detail fields of a Python-side failure, read as the C detail record is."""

    set = 0

    def __init__(self, field: str, reason: str) -> None:
        self.field = field.encode()
        self.reason = reason.encode()


def _argument_names(name: str) -> tuple[str, ...]:
    """Return the public argument names of one in-scope function, in call order."""
    base = name.removesuffix("_f32").removesuffix("_dt")
    if base == "surface_tension":
        return ("terms", "t_crit", "t")
    kind = base.removeprefix("ancillary_")
    return ("terms", "t_crit", _EXACT_CRIT[kind], "t")


def _is_uncertain(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _correlation(items: Sequence[object], sigma: Sequence[float], floating: type) -> object:
    """Build the n x n correlation table from a covariance function, else the identity."""
    size = len(items)
    table = (floating * (size * size))()
    for i in range(size):
        for j in range(size):
            cov = getattr(items[i], "covariance", None)
            if i == j or cov is None or sigma[i] == 0.0 or sigma[j] == 0.0:
                table[i * size + j] = 1.0 if i == j else 0.0
            else:
                table[i * size + j] = float(cov(items[j])) / (sigma[i] * sigma[j])
    return table


def _real(value: object, label: str) -> float:
    """Return a plain float of a number attribute, or raise a clear type error."""
    if isinstance(value, bool) or not isinstance(value, _NUMBER):
        try:
            return float(value)  # type: ignore[arg-type]
        except (TypeError, ValueError):
            message = f"{label} must be a real number"
            raise TypeError(message) from None
    return float(value)


def wrap(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Return `plain` with the uncertain overload; the plain-number path calls `plain` at once."""
    names = _argument_names(name)
    single = name.endswith("_f32")
    floating = ct.c_float if single else ct.c_double
    term = ctype("ancillary_term_f32" if single else "ancillary_term")
    out_type = _measured_out(floating)
    native = getattr(
        LIB, "rm_helmholtz_" + name.removesuffix("_f32") + "_propagate" + ("_f32" if single else "")
    )
    exact = len(names) - 1
    native.restype = ct.c_int32
    native.argtypes = [
        ct.POINTER(term),
        ct.c_size_t,
        *([floating] * (exact - 1)),
        ct.POINTER(floating),
        ct.POINTER(floating),
        ct.POINTER(floating),
        ct.POINTER(out_type),
        ct.POINTER(floating),
        ct.c_void_p,
    ]

    def uncertain(args: tuple, keywords: dict) -> object:
        """Evaluate with the measured t, or return None when no argument carries an uncertainty."""
        if len(args) > len(names) or any(key not in names for key in keywords):
            return NotImplemented
        bound = dict(zip(names, args, strict=False))
        bound.update(keywords)
        carried = [key for key in names[1:] if key in bound and _is_uncertain(bound[key])]
        for key in names[1:]:
            sample = bound.get(key)
            if isinstance(sample, (list, tuple)) and any(_is_uncertain(item) for item in sample):
                message = f"{key}: an uncertain sample is not allowed in a batch array"
                raise TypeError(message)
        extra = [key for key in carried if key != "t"]
        if extra:
            message = f"{extra[0]} takes no uncertainty here; only t does"
            raise TypeError(message)
        if not carried:
            return NotImplemented
        if len(bound) != len(names):
            message = f"{name} expects {len(names)} arguments"
            raise TypeError(message)
        item = bound["t"]
        nominal = _real(item.nominal, "t.nominal")
        sigma = _real(item.std_dev, "t.std_dev")
        items = [item]
        terms = bound["terms"]
        inputs = (term * len(terms))(*(build(term, entry) for entry in terms))
        crit = [_real(bound[key], key) for key in names[1:-1]]
        out, grad = out_type(), (floating * 1)()
        detail = TYPES["error_detail"]()
        status = native(
            inputs,
            len(terms),
            *crit,
            (floating * 1)(nominal),
            (floating * 1)(sigma),
            _correlation(items, [sigma], floating),
            ct.byref(out),
            grad,
            ct.byref(detail),
        )
        if status:
            raise _STATUS.get(status & 255, InvalidInputError)(status, detail)
        kind, position = out.note & 255, (out.note >> 8) - 1
        label = names[1:][position] if 0 <= position < 1 else "t"
        if kind == 2 or math.isnan(out.value):
            reason = LIB.rm_helmholtz_note_text(out.note)
            raise NoValueError(9, _Detail(label, reason.decode() if reason else "unavailable"))
        if kind == 1:
            text = LIB.rm_helmholtz_note_text(out.note)
            message = f"near_limit: {label}: {text.decode() if text else 'input limit or corner'}"
            warnings.warn(message, NearLimitWarning, stacklevel=3)
        return out.value + grad[0] * (item - nominal)

    @wraps(plain)
    def call(*args: object, **keywords: object) -> object:
        for position, value in enumerate(args):
            if position and not isinstance(value, _NUMBER):
                break
        else:
            if all(isinstance(value, _NUMBER) for key, value in keywords.items() if key != "terms"):
                return plain(*args, **keywords)
        result = uncertain(args, keywords)
        return plain(*args, **keywords) if result is NotImplemented else result

    return call


NAMES = tuple(
    base + suffix
    for suffix in ("", "_f32")
    for base in (
        "ancillary_pressure",
        "ancillary_pressure_dt",
        "ancillary_liquid_density",
        "ancillary_liquid_density_dt",
        "ancillary_vapor_density",
        "ancillary_vapor_density_dt",
        "surface_tension",
        "surface_tension_dt",
    )
)
