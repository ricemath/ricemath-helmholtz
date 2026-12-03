"""Replay every native fixture row through the public Python package."""

import math
import os
import re
import struct
from dataclasses import astuple, dataclass, is_dataclass, replace
from pathlib import Path
from unittest.mock import patch

import pytest
import ricemath_helmholtz as helm
from ricemath_helmholtz._native import LAYOUTS

# Number: public name, input layout, integer argument positions, leading scalar count.
FUNCTIONS = {
    0: ("alpha0", "ideal", (), 0),
    1: ("alphar", "residual", (), 0),
    2: ("power_terms", "power_term", (), 2),
    3: ("gauss_terms", "gauss_term", (), 2),
    4: ("nonanalytic_terms", "nonanalytic_term", (), 2),
    5: ("ancillary_pressure", "ancillary_term", (), 3),
    6: ("ancillary_liquid_density", "ancillary_term", (), 3),
    7: ("ancillary_vapor_density", "ancillary_term", (), 3),
    8: ("state", "fluid", (), 0),
    9: ("density_pt", "fluid", (3,), 0),
    10: ("flash_pt", "fluid", (), 0),
    11: ("saturation_t", "fluid", (), 0),
    12: ("saturation_p", "fluid", (), 0),
    13: ("virial_b", "fluid", (), 0),
    14: ("virial_c", "fluid", (), 0),
    15: ("boyle_temperature", "fluid", (), 0),
    16: ("surface_tension", "ancillary_term", (), 2),
    17: ("surface_tension_dt", "ancillary_term", (), 2),
    18: ("ancillary_pressure_dt", "ancillary_term", (), 3),
    19: ("ancillary_liquid_density_dt", "ancillary_term", (), 3),
    20: ("ancillary_vapor_density_dt", "ancillary_term", (), 3),
    21: ("sinh_cosh_terms", "hyperbolic", (), 0),
    22: ("double_exp_terms", "double_exp_term", (), 2),
    23: ("spinodal_densities", "fluid", (), 0),
    24: ("ancillary_temperature", "ancillary_term", (), 4),
    25: ("saturation_p_from_ancillary", "automatic", (), 0),
    26: ("state_derived", "fluid", (), 0),
    27: ("vaporization", "fluid", (), 0),
    28: ("saturation_slopes", "fluid", (), 0),
    29: ("flash_ph", "fluid", (), 0),
    30: ("flash_ps", "fluid", (), 0),
    31: ("flash_tq", "fluid", (), 0),
    32: ("flash_pq", "fluid", (), 0),
    33: ("flash_trho", "fluid", (), 0),
    34: ("virial_b_dt", "fluid", (), 0),
    35: ("joule_thomson_zero_density", "fluid", (), 0),
    36: ("joule_thomson_inversion_zero_density", "fluid", (), 0),
}
FIELDS = {
    name: tuple(entry.split(":")[0] for entry in fields)
    for name, *fields in LAYOUTS
    if not name.endswith("_f32")
}
INTEGER_FIELDS = {"d", "l", "ld", "lt"}


def decode(text: str) -> list[float]:
    """Decode the stream's f64 hex, including exactly promoted f32 outputs."""
    if text == "-":
        return []
    words = text.split(",")
    assert all(re.fullmatch("[0-9a-f]{16}", word) for word in words), text
    return [struct.unpack(">d", bytes.fromhex(word))[0] for word in words]


@dataclass(frozen=True)
class Row:
    """One reference call, suitable for sequential or threaded replay."""

    precision: str
    number: int
    label: str
    args: str
    results: str
    status: int
    field: str


def decode_line(line: str) -> Row:
    """Validate and decode one R line without calling the package."""
    tag, precision, number, label, args, results, status, field = line.split("\t")
    assert tag == "R", line
    assert precision in ("53", "24"), line
    decode(args)
    decode(results)
    return Row(precision, int(number), label, args, results, int(status), field)


def read_rows() -> list[Row]:
    """Read the required stream and verify its unique terminal count."""
    source = os.environ.get("RICEMATH_HELMHOLTZ_RESULTS")
    assert source, "RICEMATH_HELMHOLTZ_RESULTS must name the Rust fixture result stream"
    rows, end = [], None
    for line in Path(source).read_text().splitlines():
        assert end is None, "row after END"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), line
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "END is missing"
    assert len(rows) == end, "R count differs from END"
    return rows


class Reader:
    """Translate flat input lists to caller-owned Python model mappings."""

    def __init__(self, values: list[float]) -> None:
        """Retain an iterator over this call's decoded arguments."""
        self.values = iter(values)

    def terms(self, kind: str, count: int) -> list[dict]:
        """Read terms, preserving integer coefficients as Python integers."""
        return [
            {
                field: int(value) if field in INTEGER_FIELDS else value
                for field in FIELDS[kind]
                for value in [next(self.values)]
            }
            for _ in range(count)
        ]

    def rest(self, kind: str) -> list[dict]:
        """Read the remaining uncounted term sequence."""
        values = list(self.values)
        width = len(FIELDS[kind])
        assert len(values) % width == 0
        return Reader(values).terms(kind, len(values) // width)

    def model(self, kind: str) -> dict:
        """Read ideal, residual or complete fluid model data."""
        if kind == "fluid":
            constants = {field: next(self.values) for field in FIELDS[kind][:8]}
            return constants | {"ideal": self.model("ideal"), "residual": self.model("residual")}
        if kind == "ideal":
            constants = {field: next(self.values) for field in ("a1", "a2", "c")}
            groups = (("power", "ideal_power"), ("planck", "planck_einstein"))
        else:
            constants = {}
            groups = (
                ("power", "power_term"),
                ("gauss", "gauss_term"),
                ("nonanalytic", "nonanalytic_term"),
            )
        counts = [int(next(self.values)) for _ in groups]
        return constants | {
            field: self.terms(term, count)
            for (field, term), count in zip(groups, counts, strict=True)
        }


def arguments(number: int, values: list[float]) -> list:
    """Reorder a wire call into the named Python signature."""
    _, layout, integers, scalar_count = FUNCTIONS[number]
    reader = Reader(values)
    if layout == "automatic":
        fluid = reader.model("fluid")
        tm, pressure = next(reader.values), next(reader.values)
        inputs = [
            fluid,
            reader.terms("ancillary_term", int(next(reader.values))),
            reader.terms("ancillary_term", int(next(reader.values))),
            reader.rest("ancillary_term"),
            tm,
            pressure,
        ]
    elif layout == "hyperbolic":
        tau = next(reader.values)
        sinh = reader.terms("planck_einstein", int(next(reader.values)))
        inputs = [sinh, reader.rest("planck_einstein"), tau]
    elif layout in ("fluid", "ideal", "residual"):
        inputs = [reader.model(layout), *reader.values]
    else:
        scalars = [next(reader.values) for _ in range(scalar_count)]
        inputs = [reader.rest(layout), *scalars]
    for position in integers:
        inputs[position] = int(inputs[position])
    return inputs


def coefficient_position(layout: str, field: str, inputs: list) -> int | None:
    """Locate invalid coefficients checked by C before scalar domain checks."""
    if layout == "ancillary_term" and field == "t":
        if any(not math.isfinite(term["t"]) or term["t"] <= 0 for term in inputs[0]):
            return 0
        return None
    if layout == "hyperbolic" and field in ("v", "theta"):
        for terms, position in zip(inputs[:2], (0, 2), strict=True):
            if any(
                not math.isfinite(term[field]) or (field == "theta" and term[field] <= 0)
                for term in terms
            ):
                return position
        message = "reference coefficient error has no invalid hyperbolic coefficient"
        raise AssertionError(message)
    return 0 if field in FIELDS.get(layout, ()) else None


def c_status(row: Row, inputs: list) -> int:
    """Translate reference logical positions to documented expanded C positions."""
    kind, slot = row.status & 255, (row.status >> 8) - 1
    _, layout, _, scalars = FUNCTIONS[row.number]
    if kind != 1:
        return row.status
    if row.field == "rho_v0":
        # The stream uses vapor_start; the C status names the core rho_v0 field.
        position = {11: 3, 12: 4, 27: 3, 28: 3, 31: 4, 32: 5, 33: 4}[row.number]
        return kind + 256 * (position + 1)
    coefficient = coefficient_position(layout, row.field, inputs)
    if coefficient is not None:
        return kind + 256 * (coefficient + 1)
    if slot >= 0:
        if scalars:
            positions = (*range(2, scalars + 2), 0)
        elif layout == "hyperbolic":
            positions = (4, 0, 2)  # tau, sinh pointer, cosh pointer
        elif layout == "automatic":
            positions = (0, 7, 8, 1, 3, 5)  # fluid, t_min, p, pressure, liquid, vapor
        else:
            return row.status
        return kind + 256 * (positions[slot] + 1)
    return row.status


def flatten(value: object) -> list:
    """Flatten immutable nested results in core field order without importing tests."""
    if is_dataclass(value) and not isinstance(value, type):
        value = astuple(value)
    if isinstance(value, tuple):
        return [item for member in value for item in flatten(member)]
    return [value]


def compare_call(row: Row) -> str | None:
    """Replay one call; return a diagnostic on any status, bit or field difference."""
    name, *_ = FUNCTIONS[row.number]
    function = getattr(helm, name + ("_f32" if row.precision == "24" else ""))
    inputs = arguments(row.number, decode(row.args))
    expected_status = c_status(row, inputs)
    got, status, field, kind, kind_name, position = "-", 0, "-", 0, "ok", None
    try:
        result = function(*inputs)
        if name == "flash_trho":
            result = (
                (result.phase, result.state)
                if result.phase == 0
                else (result.phase, result.quality, result.flash)
            )
        got = ",".join(struct.pack(">d", value).hex() for value in flatten(result))
    except helm.HelmholtzError as error:
        status, field = error.status, error.name or "-"
        kind, kind_name = error.kind, error.kind_name
        position = error.position
    expected_kind = row.status & 255
    kind_names = ("ok", "invalid_input", "no_value", "no_convergence")
    expected = (row.results, expected_status, row.field, expected_kind, kind_names[expected_kind])
    expected += ((expected_status >> 8) - 1 if expected_status >= 256 else None,)
    actual = (got, status, field, kind, kind_name, position)
    if actual != expected:
        return f"{row.label} {row.precision}/{name}: got {actual}; expected {expected}"
    return None


def test_fixture_rows_replay() -> None:
    """Given the Rust stream, when replayed, then status, bits and fields agree."""
    differences, first = 0, []
    rows = read_rows()
    for row in rows:
        difference = compare_call(row)
        if difference is not None:
            differences += 1
            if len(first) < 10:
                first.append(difference)
    assert differences == 0, f"{differences} fixture differences:\n" + "\n".join(first)
    translated = sum(
        c_status(row, arguments(row.number, decode(row.args))) != row.status for row in rows
    )
    print(
        f"Python replay: {len(rows)} fixture rows with equal bits; {translated} translated statuses"
    )


def test_every_function_covered() -> None:
    """Given the stream, then both precisions cover every function and END agrees."""
    rows = read_rows()
    seen = {(row.precision, row.number) for row in rows}
    assert seen == {(precision, number) for precision in ("53", "24") for number in FUNCTIONS}
    names = {name + suffix for name, *_ in FUNCTIONS.values() for suffix in ("", "_f32")}
    assert names == set(helm.__all__)
    assert all(callable(getattr(helm, name)) for name in names)


def test_missing_results_fails() -> None:
    """Given no results variable, when loaded, then fail and name the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_HELMHOLTZ_RESULTS", None)
        with pytest.raises(AssertionError, match="RICEMATH_HELMHOLTZ_RESULTS"):
            read_rows()


@pytest.mark.parametrize("change", ["bits", "status", "field"])
def test_replay_detects_corruption(change: str) -> None:
    """Given a corrupted reference, when compared, then report the difference."""
    row = next(row for row in read_rows() if row.status == 0)
    assert compare_call(row) is None
    if change == "bits":
        words = row.results.split(",")
        words[0] = f"{int(words[0], 16) ^ 1:016x}"
        row = replace(row, results=",".join(words))
    elif change == "status":
        row = replace(row, status=2)
    else:
        row = replace(row, field="unexpected")
    assert compare_call(row) is not None


@pytest.mark.parametrize(
    ("stream", "message"),
    [("", "END is missing"), ("END 1", "R count differs"), ("END 0\nEND 0", "row after END")],
)
def test_invalid_stream_fails(tmp_path: Path, stream: str, message: str) -> None:
    """Given a missing, wrong or duplicate END, when loaded, then fail explicitly."""
    source = tmp_path / "stream.tsv"
    source.write_text(stream)
    with (
        patch.dict(os.environ, RICEMATH_HELMHOLTZ_RESULTS=str(source)),
        pytest.raises(AssertionError, match=message),
    ):
        read_rows()
