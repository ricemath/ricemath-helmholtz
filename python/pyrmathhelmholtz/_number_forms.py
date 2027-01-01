"""Same-name dispatch of scalar number forms, retaining the caller's model storage."""

import ctypes as ct
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from inspect import signature
from typing import Any

from . import _functions
from ._native import TYPES
from ._number_forms_data import SIGNATURES


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


TYPES["rm_ratio"] = _Ratio


def _is_float32(value: object) -> bool:
    """Recognize numpy only if the caller has already imported it."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _rounded(value: int | Fraction) -> float:
    """Convert checked exact inputs without silently rounding an integer component."""
    fraction = Fraction(value)
    for part in (fraction.numerator, fraction.denominator):
        if int(float(part)) != part:
            message = "integer component cannot be represented exactly by f64"
            raise ValueError(message)
    return float(fraction)


def _ratio(value: int | Fraction) -> dict[str, int]:
    """Build the C ratio record after checking both signed 64-bit components."""
    _rounded(value)
    value = Fraction(value)
    if not all(-(2**63) <= part < 2**63 for part in (value.numerator, value.denominator)):
        message = "ratio components must fit signed 64-bit integers"
        raise OverflowError(message)
    return {"num": value.numerator, "den": value.denominator}


def _wrap(name: str, plain: Callable[..., Any], single: Callable[..., Any]) -> Callable[..., Any]:
    """Generate the same-name scalar dispatcher from its indexed C declaration."""
    args = SIGNATURES[name]
    parameters = [
        ("res" if field == "residual" else field, kind)
        for field, kind in args[:-2]
        if not field.endswith("_len")
    ]
    ratio_call: Any = _functions.factory(name + "_ratio", parameters, args)
    call_signature = signature(plain)
    real_names = [
        public
        for (_, kind), public in zip(parameters, call_signature.parameters, strict=True)
        if kind == "rm_ratio"
    ]

    @wraps(plain)
    def call(*values: object, **keywords: object) -> object:
        bound = call_signature.bind(*values, **keywords)
        reals = [bound.arguments[field] for field in real_names]
        if any(isinstance(value, bool) for value in reals):
            message = "bool is not a real argument"
            raise TypeError(message)
        if all(_is_float32(value) for value in reals):
            return single(*bound.args, **bound.kwargs)
        exact = [isinstance(value, (int, Fraction)) for value in reals]
        if not any(exact):
            return plain(*values, **keywords)
        if all(exact):
            for field in real_names:
                bound.arguments[field] = _ratio(bound.arguments[field])
            return ratio_call(*bound.arguments.values())
        for field, is_exact in zip(real_names, exact, strict=True):
            if is_exact:
                bound.arguments[field] = _rounded(bound.arguments[field])
        return plain(*bound.args, **bound.kwargs)

    return call


def _single(plain: Callable[..., Any]) -> Callable[..., Any]:
    """Refuse booleans and finite values outside the single precision range."""
    call_signature = signature(plain)

    @wraps(plain)
    def call(*values: object, **keywords: object) -> object:
        bound = call_signature.bind(*values, **keywords)
        for value in bound.arguments.values():
            if isinstance(value, bool):
                message = "bool is not a real argument"
                raise TypeError(message)
            if isinstance(value, (float, int, Fraction)) or _is_float32(value):
                number = float(value)
                if math.isfinite(number) and abs(number) > float.fromhex("0x1.fffffep127"):
                    message = "real argument exceeds the f32 range"
                    raise OverflowError(message)
        return plain(*values, **keywords)

    return call


def _install(namespace: dict[str, Any]) -> None:
    """Install generated forms without adding public suffix names."""
    for name in SIGNATURES:
        single = _single(namespace[name + "_f32"])
        namespace[name + "_f32"] = single
        namespace[name] = _wrap(name, namespace[name], single)
