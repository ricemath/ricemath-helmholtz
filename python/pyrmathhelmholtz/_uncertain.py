"""Uncertain scalar inputs for the ancillary functions, through the C `_propagate` exports.

A plain call never reaches the logic of this module: the wrapper checks the number arguments first
and looks for `nominal` and `std_dev` only after one of them is not a plain number. Correlations,
warnings and availability come from C; the result is built with the arithmetic of the caller's
own number class: value + sum(g[i] * (x[i] - x[i].nominal)).
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable, Sequence
from typing import Any

from ._errors import InvalidInputError, NoValueError
from ._functions import build
from ._native import LIB, TYPES, ctype

_NUMBER = (int, float)
_EXACT_CRIT = {"pressure": "p_crit", "liquid_density": "rho_crit", "vapor_density": "rho_crit"}
_BASES = (
    "ancillary_pressure",
    "ancillary_pressure_dt",
    "ancillary_liquid_density",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density",
    "ancillary_vapor_density_dt",
    "surface_tension",
    "surface_tension_dt",
)
NAMES = tuple(base + suffix for suffix in ("", "_f32") for base in _BASES)


def _declare(function: object, result: object, arguments: list) -> None:
    """Set the ctypes signature of one exported C function."""
    for field, value in (("restype", result), ("argtypes", arguments)):
        setattr(function, field, value)


_declare(LIB.rm_helmholtz_note_text, ct.c_char_p, [ct.c_int32])


class NearLimitWarning(UserWarning):
    """A measured input sits at an input limit or at a corner of the function."""


class _Detail:
    """The detail fields of a Python-side failure, read as the C detail record is."""

    def __init__(self, field: str, reason: str) -> None:
        self.__dict__["set"] = 0
        self.field = field.encode()
        self.reason = reason.encode()


def _is_uncertain(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _real(value: object, label: str) -> float:
    """Return a plain float, or raise a clear type error naming the input."""
    try:
        return float(value)  # type: ignore[arg-type]
    except (TypeError, ValueError):
        message = f"{label} must be a real number"
        raise TypeError(message) from None


def _correlation(
    items: Sequence[object],
    sigma: Sequence[float],
    floating: type[ct.c_float] | type[ct.c_double],
) -> object:
    """Build the n x n correlation table from a covariance function, else the identity."""
    size = len(items)
    table = (floating * (size * size))()
    for i in range(size):
        for j in range(size):
            cov = getattr(items[i], "covariance", None)
            if i == j or cov is None or 0.0 in (sigma[i], sigma[j]):
                table[i * size + j] = 1.0 if i == j else 0.0
            else:
                table[i * size + j] = float(cov(items[j])) / (sigma[i] * sigma[j])
    return table


def _names(name: str) -> tuple[str, ...]:
    """Return the public argument names of one function, in call order."""
    base = name.removesuffix("_f32").removesuffix("_dt")
    if base == "surface_tension":
        return ("terms", "t_crit", "t")
    return ("terms", "t_crit", _EXACT_CRIT[base.removeprefix("ancillary_")], "t")


def _measured_out(floating: object) -> type[ct.Structure]:
    """Return the frozen C layout rm_measured_out (or the f32 form): value, std_dev, note."""
    members = [("value", floating), ("std_dev", floating), ("note", ct.c_int32)]
    return type("measured_out", (ct.Structure,), {"_fields_": members})


def _bound(names: tuple[str, ...], args: tuple, keywords: dict) -> dict | None:
    """Return the arguments by name, or None when the plain function must report the call."""
    if len(args) > len(names) or any(key not in names for key in keywords):
        return None
    bound = dict(zip(names, args, strict=False))
    bound.update(keywords)
    return bound


def _check_uncertain(name: str, names: tuple[str, ...], bound: dict) -> bool:
    """Return True when t is uncertain; raise TypeError for any other use of an uncertainty."""
    for key in names[1:]:
        sample = bound.get(key)
        if isinstance(sample, (list, tuple)) and any(_is_uncertain(item) for item in sample):
            message = f"{key}: an uncertain sample is not allowed in a batch array"
            raise TypeError(message)
    carried = [key for key in names[1:] if _is_uncertain(bound.get(key))]
    wrong = [key for key in carried if key != "t"]
    if wrong:
        message = f"{wrong[0]} takes no uncertainty here; only t does"
        raise TypeError(message)
    if carried and len(bound) != len(names):
        message = f"{name} expects {len(names)} arguments"
        raise TypeError(message)
    return bool(carried)


def _report(out: ct.Structure, label: str) -> None:
    """Raise for an unavailable output; warn for a near-limit note."""
    kind = out.note & 255
    text = LIB.rm_helmholtz_note_text(out.note)
    text = text.decode() if text else "input limit or corner"
    if kind == 2 or math.isnan(out.value):
        raise NoValueError(9, _Detail(label, text))
    if kind == 1:
        warnings.warn(f"near_limit: {label}: {text}", NearLimitWarning, stacklevel=4)


def wrap(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Return `plain` with the uncertain overload; the plain-number path calls `plain` at once."""
    names = _names(name)
    single = name.endswith("_f32")
    floating: Any = ct.c_float if single else ct.c_double
    term: Any = ctype("ancillary_term_f32" if single else "ancillary_term")
    out_type: Any = _measured_out(floating)
    native = getattr(LIB, f"rm_helmholtz_{name.removesuffix('_f32')}_propagate{'_f32' * single}")
    _declare(
        native,
        ct.c_int32,
        [
            ct.POINTER(term),
            ct.c_size_t,
            *([floating] * (len(names) - 2)),
            *([ct.POINTER(floating)] * 3),
            ct.POINTER(out_type),
            ct.POINTER(floating),
            ct.c_void_p,
        ],
    )

    def evaluate(bound: dict) -> object:
        item, terms = bound["t"], bound["terms"]
        nominal, sigma = _real(item.nominal, "t.nominal"), _real(item.std_dev, "t.std_dev")
        crit = [_real(bound[key], key) for key in names[1:-1]]
        out, grad, detail = out_type(), (floating * 1)(), TYPES["error_detail"]()
        status = native(
            (term * len(terms))(*(build(term, entry) for entry in terms)),
            len(terms),
            *crit,
            (floating * 1)(nominal),
            (floating * 1)(sigma),
            _correlation([item], [sigma], floating),
            ct.byref(out),
            grad,
            ct.byref(detail),
        )
        if status:
            raise (NoValueError if status & 255 == 9 else InvalidInputError)(status, detail)
        _report(out, "t")
        return out.value + grad[0] * (item - nominal)

    def call(*args: object, **keywords: object) -> object:
        for position, value in enumerate(args):
            if position and not isinstance(value, _NUMBER):
                break
        else:
            if all(isinstance(value, _NUMBER) for key, value in keywords.items() if key != "terms"):
                return plain(*args, **keywords)
        bound = _bound(names, args, keywords)
        if bound is None or not _check_uncertain(name, names, bound):
            return plain(*args, **keywords)
        return evaluate(bound)

    call.__name__, call.__doc__ = plain.__name__, plain.__doc__
    call.__wrapped__ = plain  # type: ignore[attr-defined]
    return call
