"""Mixture and departure functions over the C library (X56); inputs are mappings and sequences.

Each function has an f64 form and an `_f32` form.
At most 8 components and 28 pairs, as the C library.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._functions import build, result_of
from ._native import LIB, TYPES, ctype

_LAYOUTS = (
    ("gerg_term", "n d:uint32_t t eta epsilon beta gamma"),
    ("pure_critical", "t_c rho_c"),
    ("gerg_pair", "beta_t gamma_t beta_v gamma_v"),
    ("lj_pair", "zeta_t zeta_v"),
    ("reducing", "t_r rho_r"),
    ("component", "critical:pure_critical ideal:ideal residual:residual"),
    ("departure_pair", "f power:power_term* power_len:size_t gerg:gerg_term* gerg_len:size_t"),
    ("mixture_values", "ideal:derivs residual:derivs"),
)

for _suffix, _float in (("", "double"), ("_f32", "float")):
    for _name, _fields in _LAYOUTS:
        _members = []
        for _entry in _fields.split():
            _field, _, _kind = _entry.partition(":")
            if not _kind:
                _kind = _float
            elif _kind not in {"uint32_t", "size_t"}:
                _kind = _kind.replace("*", "") + _suffix + ("*" if "*" in _kind else "")
            _members.append((_field, ctype(_kind)))
        TYPES[_name + _suffix] = type(_name + _suffix, (ct.Structure,), {"_fields_": _members})
    _kind = "reducing" + _suffix
    _result = TYPES[_kind]
    _d, _p = "derivs" + _suffix, ct.POINTER
    _f = ctype(_float)
    _err = ct.POINTER(TYPES["error_detail"])
    _size = ct.c_size_t
    for _name, _pair in (("gerg", "gerg_pair"), ("lj", "lj_pair")):
        _fn = getattr(LIB, f"rm_helmholtz_reducing_{_name}{_suffix}")
        _fn.argtypes = [
            _p(_f), _p(TYPES["pure_critical" + _suffix]), _size,
            _p(TYPES[_pair + _suffix]), _size,
            _p(_f), _p(_f), _p(_result), _err,
        ]  # fmt: skip
        _fn.restype = ct.c_int32
    _mix = [_p(TYPES["component" + _suffix]), _size, _p(TYPES["reducing" + _suffix]), _f, _f]
    _out = [_p(_f), _p(_f), _p(TYPES["mixture_values" + _suffix])]
    _fn = getattr(LIB, "rm_helmholtz_mixture_alpha" + _suffix)
    _fn.argtypes = [_p(_f), *_mix, *_out, _err]
    _fn.restype = ct.c_int32
    _fn = getattr(LIB, "rm_helmholtz_mixture_alpha_departure" + _suffix)
    _fn.argtypes = [_p(_f), *_mix, *_out, _p(TYPES["departure_pair" + _suffix]), _size, _err]
    _fn.restype = ct.c_int32
    _fn = getattr(LIB, "rm_helmholtz_departure" + _suffix)
    _fn.argtypes = [
        _p(_f), _size, _p(TYPES["departure_pair" + _suffix]), _size, _f, _f,
        _p(_f), _p(TYPES[_d]), _err,
    ]  # fmt: skip
    _fn.restype = ct.c_int32


@dataclass(frozen=True)
class ReducingValues:
    """Reducing temperature and density with their composition derivatives."""

    t_r: float
    rho_r: float
    dt_dx: tuple
    drho_dx: tuple


@dataclass(frozen=True)
class MixtureValues:
    """Ideal and residual derivatives (a, a_d, a_t, a_dd, a_dt, a_tt) with composition terms."""

    ideal: object
    residual: object
    ideal_dx: tuple
    residual_dx: tuple


@dataclass(frozen=True)
class DepartureValues:
    """Departure derivatives with the composition derivatives `dx`."""

    derivs: object
    dx: tuple


def _array(kind: type, values: Sequence[object]) -> object:
    """Return a C array of `kind` from a sequence (one mapping each for a structure)."""
    items = (build(kind, v) if issubclass(kind, ct.Structure) else v for v in values)
    return (kind * len(values))(*items)


def _precision(suffix: str) -> type:
    """Return the C float type of the precision suffix."""
    return ctype("float" if suffix else "double")


def _reducing_body(name: str, pair: str, suffix: str, values: Sequence[object]) -> ReducingValues:
    """Call a reducing function with the arguments `(x, pure, pairs)`."""
    x, pure, pairs = values
    _float = _precision(suffix)
    pure_kind, pair_kind = TYPES["pure_critical" + suffix], TYPES[pair + suffix]
    out, detail = TYPES["reducing" + suffix](), TYPES["error_detail"]()
    dt, drho = (_float * len(x))(), (_float * len(x))()
    status = getattr(LIB, f"rm_helmholtz_{name}{suffix}")(
        _array(_float, x), _array(pure_kind, pure), len(pure), _array(pair_kind, pairs),
        len(pairs), dt, drho, ct.byref(out), ct.byref(detail),
    )  # fmt: skip
    check(status, detail)
    return ReducingValues(out.t_r, out.rho_r, tuple(dt), tuple(drho))


def _mixture_body(name: str, suffix: str, values: Sequence[object]) -> MixtureValues:
    """Call a mixture function with `(x, components, reducing, delta, tau[, pairs])`."""
    x, components, reducing, delta, tau, *rest = values
    _float = _precision(suffix)
    a, b = (_float * len(x))(), (_float * len(x))()
    out, detail = TYPES["mixture_values" + suffix](), TYPES["error_detail"]()
    args = [
        _array(_float, x), _array(TYPES["component" + suffix], components), len(components),
        ct.byref(build(TYPES["reducing" + suffix], reducing)), delta, tau, a, b, ct.byref(out),
    ]  # fmt: skip
    if rest:
        args += [_array(TYPES["departure_pair" + suffix], rest[0]), len(rest[0])]
    check(getattr(LIB, f"rm_helmholtz_{name}{suffix}")(*args, ct.byref(detail)), detail)
    return MixtureValues(result_of(out.ideal), result_of(out.residual), tuple(a), tuple(b))


def _departure_body(suffix: str, values: Sequence[object]) -> DepartureValues:
    """Call `departure` with the arguments `(x, pairs, delta, tau)`."""
    x, pairs, delta, tau = values
    _float = _precision(suffix)
    dx = (_float * len(x))()
    out, detail = TYPES["derivs" + suffix](), TYPES["error_detail"]()
    status = getattr(LIB, "rm_helmholtz_departure" + suffix)(
        _array(_float, x), len(x), _array(TYPES["departure_pair" + suffix], pairs), len(pairs),
        delta, tau, dx, ct.byref(out), ct.byref(detail),
    )  # fmt: skip
    check(status, detail)
    return DepartureValues(result_of(out), tuple(dx))


def _public(
    name: str, parameters: str, body: Callable[[Sequence[object]], object]
) -> Callable[..., object]:
    """Make the public function `name` with positional-or-keyword `parameters`."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()]
    )

    def call(*values: object, **keywords: object) -> object:
        return body(tuple(signature.bind(*values, **keywords).arguments.values()))

    call.__name__ = name
    call.__doc__ = f"Evaluate {name} in molar SI units; inputs are mappings and sequences."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


MIXTURE_FUNCTIONS = []
for _s in ("", "_f32"):
    _pair_args = "x pure pairs"
    _mix_args = "x components reducing delta tau"
    for _fn in (
        _public(
            "reducing_gerg" + _s, _pair_args,
            lambda v, s=_s: _reducing_body("reducing_gerg", "gerg_pair", s, v),
        ),
        _public(
            "reducing_lj" + _s, _pair_args,
            lambda v, s=_s: _reducing_body("reducing_lj", "lj_pair", s, v),
        ),
        _public(
            "mixture_alpha" + _s,
            _mix_args,
            lambda v, s=_s: _mixture_body("mixture_alpha", s, v),
        ),
        _public(
            "mixture_alpha_departure" + _s, _mix_args + " pairs",
            lambda v, s=_s: _mixture_body("mixture_alpha_departure", s, v),
        ),
        _public("departure" + _s, "x pairs delta tau", lambda v, s=_s: _departure_body(s, v)),
    ):  # fmt: skip
        globals()[_fn.__name__] = _fn
        MIXTURE_FUNCTIONS.append(_fn.__name__)
