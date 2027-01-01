"""Given real argument types, the same public name chooses the indexed number form."""

import csv
import struct
import subprocess
import sys
from collections.abc import Callable
from dataclasses import astuple, is_dataclass
from fractions import Fraction
from pathlib import Path

import pyrmathhelmholtz as helm
import pytest
from number_forms_examples import EXAMPLES
from pyrmathhelmholtz._number_forms_data import SIGNATURES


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
        helm.sublimation_pressure(t=True)


def test_zero_denominator_is_refused() -> None:
    """Given a zero denominator, when constructing the input, then Fraction refuses it."""
    with pytest.raises(ZeroDivisionError):
        helm.sublimation_pressure(Fraction(1, 0))


def test_float32_dispatch_and_overflow() -> None:
    """Given imported numpy, when all reals are float32, then the f32 call is selected."""
    numpy = pytest.importorskip("numpy")
    value = numpy.float32(260)
    assert helm.sublimation_pressure(value) == helm.sublimation_pressure_f32(value)
    with pytest.raises(OverflowError):
        helm.water_viscosity_f32(1e40, 998.0)


def test_no_numpy_import() -> None:
    """Given no numpy import, when plain functions run, then numpy stays unloaded."""
    subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathhelmholtz as h; "
                "h.sublimation_pressure(260.0); assert 'numpy' not in sys.modules"
            ),
        ],
        check=True,
    )


def _bits(value: object) -> object:
    """Compare IEEE bits, including the NaN markers in flash results."""
    if isinstance(value, float):
        return struct.pack("!d", value)
    if isinstance(value, tuple):
        return tuple(_bits(item) for item in value)
    return value


def _outcome(function: Callable[..., object], args: list) -> object:
    """Record either the numerical values or the native error of an indexed example."""
    try:
        value = function(*args)
    except helm.HelmholtzError as error:
        return type(error), str(error)
    return _bits(astuple(value) if is_dataclass(value) and not isinstance(value, type) else value)


@pytest.mark.parametrize("name", EXAMPLES)
def test_indexed_examples(name: str) -> None:
    """Given each index example, when each supported form runs, then plain results agree."""
    args = EXAMPLES[name]
    parameters = [
        (field, kind) for field, kind in SIGNATURES[name][:-2] if not field.endswith("_len")
    ]
    positions = [i for i, (_, kind) in enumerate(parameters) if kind == "rm_ratio"]
    exact = [Fraction(str(value)) if i in positions else value for i, value in enumerate(args)]
    plain = [float(value) if i in positions else value for i, value in enumerate(args)]
    function = getattr(helm, name)
    assert _outcome(function, exact) == _outcome(function, plain)
    integers = [int(value) if i in positions else value for i, value in enumerate(args)]
    rounded = [float(value) if i in positions else value for i, value in enumerate(integers)]
    assert _outcome(function, integers) == _outcome(function, rounded)
    numpy = pytest.importorskip("numpy")
    single = [numpy.float32(value) if i in positions else value for i, value in enumerate(args)]
    assert _outcome(function, single) == _outcome(getattr(helm, name + "_f32"), single)


def test_index_coverage() -> None:
    """Given the shared index, when checked, then each form has dispatch or a page reason."""
    root = Path(__file__).resolve().parents[2]
    rows = csv.DictReader((root / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
    page = (
        (root / "python/README.md")
        .read_text()
        .split("## Number types\n")[1]
        .split("## Accuracy")[0]
    )
    unsupported = {"ancillary_liquid_density_batch", "surface_tension_batch", "gerg_terms"}
    for row in rows:
        name = row["function"]
        if row["ratio"] != "-":
            assert name in SIGNATURES or (name in unsupported and f"`{name}`" in page), name
        if row["f32"] != "-":
            assert hasattr(helm, name + "_f32") or (name in unsupported and f"`{name}`" in page), (
                name
            )
    assert set(EXAMPLES) == set(SIGNATURES)


def test_coverage_detects_missing_form(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a removed dispatch entry, when checked, then coverage fails by name."""
    monkeypatch.delitem(SIGNATURES, "sublimation_pressure")
    with pytest.raises(AssertionError, match="sublimation_pressure"):
        test_index_coverage()


@pytest.mark.parametrize("name", EXAMPLES)
def test_indexed_large_integer_rejected(name: str) -> None:
    """Given each rounded form, when an integer is inexact, then conversion fails."""
    args = list(EXAMPLES[name])
    parameters = [
        (field, kind) for field, kind in SIGNATURES[name][:-2] if not field.endswith("_len")
    ]
    position = next(i for i, (_, kind) in enumerate(parameters) if kind == "rm_ratio")
    args[position] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(helm, name)(*args)
