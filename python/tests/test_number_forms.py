"""Given real argument types, the same public name chooses the indexed number form."""

from fractions import Fraction

import pyrmathhelmholtz as helm
import pytest


def test_ratio_and_integer_dispatch() -> None:
    """Given exact inputs, when evaluated, then rounded calls agree with plain calls."""
    expected = helm.sublimation_pressure(260.0)
    assert helm.sublimation_pressure(260) == expected
    assert helm.sublimation_pressure(Fraction(260)) == expected


def test_large_integer_is_refused() -> None:
    """Given an inexact integer, when rounded, then conversion fails before evaluation."""
    with pytest.raises((ValueError, OverflowError)):
        helm.water_viscosity(2**53 + 1, 998)
    with pytest.raises((ValueError, OverflowError)):
        helm.water_viscosity(2**53 + 1, 998.0)


def test_bool_is_refused() -> None:
    """Given a boolean real input, when called, then it is refused."""
    with pytest.raises(TypeError):
        helm.sublimation_pressure(True)


def test_zero_denominator_is_refused() -> None:
    """Given a zero denominator, when constructing the input, then Fraction refuses it."""
    with pytest.raises(ZeroDivisionError):
        helm.sublimation_pressure(Fraction(1, 0))
