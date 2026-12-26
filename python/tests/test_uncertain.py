"""Uncertain scalar calls: the same-name functions take a number with nominal and std_dev."""

import inspect
import math
import struct
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Any, overload

import pyrmathhelmholtz as helm
import pytest
from pyrmathhelmholtz import _functions
from pyrmathhelmholtz._uncertain import NAMES

loose: Any = helm
ROOT = Path(__file__).resolve().parents[2]
TERMS = [{"n": -4.0, "t": 1.5}, {"n": 1.25, "t": 2.5}, {"n": 0.75, "t": 1.75}]
TC, XC = 250.0, 2.0e6
EXACT = {
    "ancillary_pressure": (XC,),
    "ancillary_pressure_dt": (XC,),
    "ancillary_liquid_density": (XC,),
    "ancillary_liquid_density_dt": (XC,),
    "ancillary_vapor_density": (XC,),
    "ancillary_vapor_density_dt": (XC,),
    "surface_tension": (),
    "surface_tension_dt": (),
}


class Num:
    """A small number with nominal, std_dev, covariance and the operators the wrapper needs."""

    def __init__(self, nominal: float, sources: dict | None = None) -> None:
        """Hold the nominal value and one coefficient per independent source."""
        self.nominal = nominal
        self.sources = sources or {}

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of all sources together."""
        return math.sqrt(sum(c * c for c in self.sources.values()))

    def covariance(self, other: "Num") -> float:
        """Return the covariance with another number."""
        return sum(c * other.sources.get(k, 0.0) for k, c in self.sources.items())

    def _scaled(self, factor: float, shift: float) -> "Num":
        sources = {k: c * factor for k, c in self.sources.items()}
        return Num(self.nominal * factor + shift, sources)

    def __add__(self, other: "float | Num") -> "Num":
        """Add a plain number or another number, keeping the sources."""
        if isinstance(other, Num):
            keys = self.sources.keys() | other.sources.keys()
            sources = {k: self.sources.get(k, 0.0) + other.sources.get(k, 0.0) for k in keys}
            return Num(self.nominal + other.nominal, sources)
        return self._scaled(1.0, other)

    __radd__ = __add__

    def __sub__(self, other: "float | Num") -> "Num":
        """Subtract a plain number or another number."""
        return self + (other * -1.0)

    def __mul__(self, other: float) -> "Num":
        """Multiply by a plain number."""
        return self._scaled(other, 0.0)

    __rmul__ = __mul__


class Fixed(Num):
    """A number whose std_dev is set directly, so that it can be invalid."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Hold the nominal value and a fixed standard deviation."""
        super().__init__(nominal, {"a": 1.0})
        self._std_dev = std_dev

    @property
    def std_dev(self) -> float:
        """Return the fixed value."""
        return self._std_dev


def reference_rows() -> list[tuple[str, float, float, float, float]]:
    """Return the rows `anc` of the reference file: name, t, u, gradient, std_dev."""
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        f = line.split("\t")
        if f[0] == "anc":
            rows.append((f[1], float(f[2]), float(f[3]), float(f[4]), float(f[5])))
    return rows


def plain_of(name: str) -> Callable[..., float]:
    """Return the function before the uncertain wrapper."""
    return getattr(_functions, name)


def bits(x: float) -> bytes:
    """Return the 8 bytes of a double."""
    return struct.pack("<d", x)


@overload
def call(name: str, t: float) -> float: ...


@overload
def call(name: str, t: Num | list[Num]) -> Num: ...


def call(name: str, t: object) -> float | Num:
    """Call a public function with the shared terms and constants."""
    return getattr(helm, name)(TERMS, TC, *EXACT[name], t)


def test_python_unchanged_plain_calls() -> None:
    """Given plain arguments, then result bits, signature and errors equal the plain function."""
    for name in NAMES:
        function = getattr(helm, name)
        assert str(inspect.signature(function)) == str(inspect.signature(function.__wrapped__))
    for name, t, _, _, _ in reference_rows():
        assert bits(call(name, t)) == bits(plain_of(name)(TERMS, TC, *EXACT[name], t))
        assert bits(call(name, int(t))) == bits(plain_of(name)(TERMS, TC, *EXACT[name], int(t)))
    with pytest.raises(helm.InvalidInputError) as plain:
        plain_of("surface_tension")(TERMS, TC, 300.0)
    with pytest.raises(helm.InvalidInputError) as wrapped:
        helm.surface_tension(TERMS, TC, 300.0)
    assert str(plain.value) == str(wrapped.value)
    with pytest.raises(TypeError):
        loose.surface_tension(TERMS, TC)


def test_python_uncertain_scalar_calls() -> None:
    """Given the reference rows, then nominal bits equal the plain result and std_dev matches."""
    for name, t, u, grad, sd in reference_rows():
        x = Num(t, {"a": u})
        result = call(name, x)
        assert bits(result.nominal) == bits(plain_of(name)(TERMS, TC, *EXACT[name], t))
        assert result.std_dev == pytest.approx(sd, rel=1e-9, abs=0.0)
        assert result.sources["a"] == pytest.approx(grad * u, rel=1e-9)
    exact = call("ancillary_pressure", Num(200.0, {"a": 0.0}))
    assert exact.std_dev == 0.0
    keyword = helm.ancillary_pressure(TERMS, TC, XC, t=Num(200.0, {"a": 0.5}))
    assert keyword.std_dev > 0.0


def test_python_f32_uncertain_calls() -> None:
    """Given a single-precision function, then the nominal is the plain single-precision value."""
    x = Num(200.0, {"a": 0.5})
    result = helm.surface_tension_f32(TERMS, TC, x)
    assert result.nominal == helm.surface_tension_f32(TERMS, TC, 200.0)
    assert result.std_dev > 0.0


def test_python_shared_input_correlation() -> None:
    """Given a shared input in two calls, then subtraction gives the combined derivative."""
    x = Num(200.0, {"a": 0.5})
    first = call("ancillary_pressure", x)
    again = call("ancillary_pressure", x)
    assert (first - again).std_dev == 0.0
    other = call("ancillary_pressure_dt", x)
    assert (first - other).std_dev == pytest.approx(
        abs(first.sources["a"] - other.sources["a"]), rel=1e-12
    )
    independent = call("ancillary_pressure", Num(200.0, {"b": 0.5}))
    assert (first - independent).std_dev == pytest.approx(math.sqrt(2) * first.std_dev, rel=1e-12)
    assert (2.0 * first + 3.0).sources["a"] == pytest.approx(2.0 * first.sources["a"])


def test_python_rejected_inputs() -> None:
    """Given bad deviations, inputs out of range or arrays of uncertain samples, then it raises."""
    for bad in (-1.0, math.nan, math.inf):
        with pytest.raises(helm.InvalidInputError, match="std_dev"):
            call("surface_tension", Fixed(200.0, bad))
    with pytest.raises(helm.InvalidInputError):
        call("surface_tension", Num(300.0, {"a": 0.5}))
    with pytest.raises(TypeError, match="batch array"):
        call("surface_tension", [Num(200.0, {"a": 0.5})])
    with pytest.raises(TypeError, match="t_crit"):
        loose.surface_tension(TERMS, Num(TC, {"a": 1.0}), 200.0)
    with pytest.raises(TypeError):
        loose.surface_tension(TERMS, TC, Num(math.nan, {"a": "x"}))


def test_python_limit_warning() -> None:
    """Given an input at a limit, then NearLimitWarning names it and the result is complete."""
    assert issubclass(helm.NearLimitWarning, UserWarning)
    with pytest.warns(helm.NearLimitWarning, match="near_limit: t"):
        result = call("ancillary_pressure", Num(249.5, {"a": 0.5}))
    assert result.std_dev > 0.0
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        call("ancillary_pressure", Num(200.0, {"a": 0.5}))
