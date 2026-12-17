"""Mixture and departure functions over the C library (X56); inputs are mappings and sequences.

Each function has an f64 form and an `_f32` form. At most 8 components and 28 pairs, as the C library.
"""

import ctypes as ct
from collections.abc import Sequence
from dataclasses import dataclass

from ._errors import check
from ._functions import RESULTS, build, result_of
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
            elif _kind != "uint32_t" and _kind != "size_t":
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
    """Ideal and residual derivatives (a, a_d, a_t, a_dd, a_dt, a_tt) with composition derivatives."""

    ideal: object
    residual: object
    ideal_dx: tuple
    residual_dx: tuple


@dataclass(frozen=True)
class DepartureValues:
    """Departure derivatives with the composition derivatives `dx`."""

    derivs: object
    dx: tuple


def _array(kind: type, values: Sequence) -> object:
    """A C array of `kind` from a sequence (a mapping each for a structure)."""
    return (kind * len(values))(*(build(kind, v) if issubclass(kind, ct.Structure) else v for v in values))


def _detail() -> object:
    return TYPES["error_detail"]()


def _finish(status: int, detail: object) -> None:
    check(status, detail)


def _reducing(name: str, pair: str, suffix: str):
    def call(x: Sequence, pure: Sequence, pairs: Sequence) -> ReducingValues:
        _float = ctype("double" if not suffix else "float")
        pure_kind, pair_kind = TYPES["pure_critical" + suffix], TYPES[pair + suffix]
        out, detail = TYPES["reducing" + suffix](), _detail()
        dt, drho = (_float * len(x))(), (_float * len(x))()
        status = getattr(LIB, f"rm_helmholtz_{name}{suffix}")(
            _array(_float, x), _array(pure_kind, pure), len(pure), _array(pair_kind, pairs),
            len(pairs), dt, drho, ct.byref(out), ct.byref(detail),
        )  # fmt: skip
        _finish(status, detail)
        return ReducingValues(out.t_r, out.rho_r, tuple(dt), tuple(drho))

    call.__name__ = name + suffix
    return call


def _mixture_call(suffix: str, name: str, x, components, reducing, delta, tau, pairs):
    """Call a mixture function; `pairs` is None for the form without departure."""
    _float = ctype("double" if not suffix else "float")
    n = len(x)
    a, b = (_float * n)(), (_float * n)()
    out, detail = TYPES["mixture_values" + suffix](), _detail()
    args = [
        _array(_float, x), _array(TYPES["component" + suffix], components), len(components),
        ct.byref(build(TYPES["reducing" + suffix], reducing)), delta, tau, a, b, ct.byref(out),
    ]  # fmt: skip
    if pairs is not None:
        args += [_array(TYPES["departure_pair" + suffix], pairs), len(pairs)]
    status = getattr(LIB, f"rm_helmholtz_{name}{suffix}")(*args, ct.byref(detail))
    _finish(status, detail)
    return MixtureValues(result_of(out.ideal), result_of(out.residual), tuple(a), tuple(b))


def _mixture(suffix: str):
    def call(x, components, reducing, delta, tau) -> MixtureValues:
        return _mixture_call(suffix, "mixture_alpha", x, components, reducing, delta, tau, None)

    call.__name__ = "mixture_alpha" + suffix
    return call


def _mixture_departure(suffix: str):
    def call(x, components, reducing, delta, tau, pairs) -> MixtureValues:
        return _mixture_call(suffix, "mixture_alpha_departure", x, components, reducing, delta, tau, pairs)

    call.__name__ = "mixture_alpha_departure" + suffix
    return call


def _departure(suffix: str):
    def call(x, pairs, delta, tau) -> DepartureValues:
        _float = ctype("double" if not suffix else "float")
        dx = (_float * len(x))()
        out, detail = TYPES["derivs" + suffix](), _detail()
        status = getattr(LIB, "rm_helmholtz_departure" + suffix)(
            _array(_float, x), len(x), _array(TYPES["departure_pair" + suffix], pairs), len(pairs),
            delta, tau, dx, ct.byref(out), ct.byref(detail),
        )  # fmt: skip
        _finish(status, detail)
        return DepartureValues(result_of(out), tuple(dx))

    call.__name__ = "departure" + suffix
    return call


MIXTURE_FUNCTIONS = []
for _s in ("", "_f32"):
    for _fn in (
        _reducing("reducing_gerg", "gerg_pair", _s),
        _reducing("reducing_lj", "lj_pair", _s),
        _mixture(_s),
        _mixture_departure(_s),
        _departure(_s),
    ):
        globals()[_fn.__name__] = _fn
        MIXTURE_FUNCTIONS.append(_fn.__name__)
