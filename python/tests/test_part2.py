"""Given Rust reference hex, the remaining wrappers return the core bits."""

import os
import struct
from dataclasses import astuple, is_dataclass
from pathlib import Path

import pytest
import ricemath_helmholtz as helm
from test_part1 import arguments, decode

NAMES = {
    8: "state",
    10: "flash_pt",
    11: "saturation_t",
    13: "virial_b",
    14: "virial_c",
    15: "boyle_temperature",
    26: "state_derived",
    27: "vaporization",
    28: "saturation_slopes",
    29: "flash_ph",
    30: "flash_ps",
    31: "flash_tq",
    32: "flash_pq",
    33: "flash_trho",
    34: "virial_b_dt",
    35: "joule_thomson_zero_density",
    36: "joule_thomson_inversion_zero_density",
}


def samples() -> list:
    """Select two distinct successful inputs for each function and precision."""
    source = Path(os.environ.get("RICEMATH_HELMHOLTZ_RESULTS", "target/python/fixture_results.tsv"))
    chosen = {}
    for line in source.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, number, _, args, result, status, _ = line.split("\t")
        k = int(number)
        if k not in NAMES or status != "0":
            continue
        name = NAMES[k] + ("_f32" if precision == "24" else "")
        variant = (
            result.split(",")[0]
            if k == 33
            else result.split(",")[-1] == "7ff8000000000000"
            if k in (29, 30)
            else None
        )
        group = chosen.setdefault((name, variant), {})
        if len(group) < 2:
            group.setdefault(args, (name, args, result))
    assert {name for name, _ in chosen} == {
        n + suffix for n in NAMES.values() for suffix in ("", "_f32")
    }
    assert all(len(group) == 2 for group in chosen.values())
    return [sample for group in chosen.values() for sample in group.values()]


def flatten(value: object) -> list:
    """Flatten immutable nested results in core field order."""
    if is_dataclass(value):
        value = astuple(value)
    if isinstance(value, tuple):
        return [item for member in value for item in flatten(member)]
    return [value]


@pytest.mark.parametrize(("name", "args", "result"), samples())
def test_core_bits(name: str, args: str, result: str) -> None:
    """Given two Rust inputs, when called, then both precisions match the core."""
    inputs = arguments(9, [*decode(args), 0])[:-1]
    got = getattr(helm, name)(*inputs)
    if name.removesuffix("_f32") == "flash_trho":
        got = (got.phase, got.state) if got.phase == 0 else (got.phase, got.quality, got.flash)
    actual = flatten(got)
    expected = decode(result)
    assert len(actual) == len(expected)
    # Hex comes from one Rust core run; promoted f32 values use struct.pack("<f", v).
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in expected]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "tail"),
    [("state", [-1, 1]), ("saturation_t", [-1, 2, 1]), ("flash_pt", [1, -1]), ("virial_b", [-1])],
)
def test_errors(suffix: str, name: str, tail: list) -> None:
    """Given invalid temperature in each module, then preserve per-call C details."""
    sample = next(s for s in samples() if s[0] == "state" + suffix)
    fluid = arguments(9, [*decode(sample[1]), 0])[0]
    with pytest.raises(helm.InvalidInputError) as caught:
        getattr(helm, name + suffix)(fluid, *tail)
    position = 2 if name == "flash_pt" else 1
    error = caught.value
    assert (error.status, error.name, error.position) == (1 + 256 * (position + 1), "t", position)
    assert error.reason == "must be finite and greater than 0"
