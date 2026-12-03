"""Given Rust reference hex, each named ctypes call returns the same bits."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path

import pytest
import ricemath_helmholtz as helm
from ricemath_helmholtz._errors import check
from ricemath_helmholtz._native import LAYOUTS, PROTOTYPES, TYPES

ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    "alpha0",
    "alphar",
    "power_terms",
    "gauss_terms",
    "nonanalytic_terms",
    "ancillary_pressure",
    "ancillary_liquid_density",
    "ancillary_vapor_density",
    "state",
    "density_pt",
    "flash_pt",
    "saturation_t",
    "saturation_p",
    "virial_b",
    "virial_c",
    "boyle_temperature",
    "surface_tension",
    "surface_tension_dt",
    "ancillary_pressure_dt",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density_dt",
    "sinh_cosh_terms",
    "double_exp_terms",
    "spinodal_densities",
    "ancillary_temperature",
    "saturation_p_from_ancillary",
]
FIELDS = {
    name: [entry.split(":")[0] for entry in fields]
    for name, *fields in LAYOUTS
    if not name.endswith("_f32")
}


def decode(text: str) -> list[float]:
    """Decode hex emitted by one Rust core run, not oracle fixture values."""
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
    )


def arguments(k: int, values: list[float]) -> list:
    """Translate the native reference stream's flat input layout to mappings."""
    a = iter(values)

    def terms(kind: str, count: int) -> list:
        return [
            dict(
                zip(
                    FIELDS[kind],
                    (
                        (int(v) if field in ("d", "l", "ld", "lt") else v)
                        for field in FIELDS[kind]
                        for v in [next(a)]
                    ),
                    strict=True,
                )
            )
            for _ in range(count)
        ]

    def remaining(kind: str) -> list:
        rest = list(a)
        return [
            dict(zip(FIELDS[kind], rest[i : i + len(FIELDS[kind])], strict=True))
            for i in range(0, len(rest), len(FIELDS[kind]))
        ]

    def model(kind: str) -> dict:
        if kind == "fluid":
            f = {key: next(a) for key in FIELDS[kind][:8]}
            return f | {"ideal": model("ideal"), "residual": model("residual")}
        kinds = (
            [("power", "ideal_power"), ("planck", "planck_einstein")]
            if kind == "ideal"
            else [
                ("power", "power_term"),
                ("gauss", "gauss_term"),
                ("nonanalytic", "nonanalytic_term"),
            ]
        )
        f = {key: next(a) for key in ("a1", "a2", "c")} if kind == "ideal" else {}
        counts = [int(next(a)) for _ in kinds]
        return f | {key: terms(term, n) for (key, term), n in zip(kinds, counts, strict=True)}

    if k in (0, 1, 9, 12, 23, 25):
        f = model({0: "ideal", 1: "residual"}.get(k, "fluid"))
        if k == 25:
            tm, p = next(a), next(a)
            return [
                f,
                terms("ancillary_term", int(next(a))),
                terms("ancillary_term", int(next(a))),
                remaining("ancillary_term"),
                tm,
                p,
            ]
        tail = list(a)
        if k == 9:
            tail[-1] = int(tail[-1])
        return [f, *tail]
    if k == 21:
        tau, count = next(a), int(next(a))
        s = terms("planck_einstein", count)
        rest = list(a)
        return [
            s,
            [
                dict(zip(FIELDS["planck_einstein"], rest[i : i + 2], strict=True))
                for i in range(0, len(rest), 2)
            ],
            tau,
        ]
    width = 2 if k in (2, 3, 4, 16, 17, 22) else 4 if k == 24 else 3
    scalars = [next(a) for _ in range(width)]
    kind = {2: "power_term", 3: "gauss_term", 4: "nonanalytic_term", 22: "double_exp_term"}.get(
        k, "ancillary_term"
    )
    return [terms(kind, (len(values) - width) // len(FIELDS[kind])), *scalars]


def samples() -> list:
    """Select two distinct successful Rust inputs per function and precision."""
    chosen = {}
    source = Path(
        os.environ.get("RICEMATH_HELMHOLTZ_RESULTS", ROOT / "target/python/fixture_results.tsv")
    )
    for line in source.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, number, _, args, result, status, _ = line.split("\t")
        k = int(number)
        if k >= len(NAMES) or status != "0" or NAMES[k] not in helm.__all__:
            continue
        name = NAMES[k] + ("_f32" if precision == "24" else "")
        group = chosen.setdefault(name, {})
        if len(group) < 2:
            group.setdefault(args, (name, k, args, result))
    assert set(chosen) == set(helm.__all__)
    assert all(len(group) == 2 for group in chosen.values())
    return [sample for group in chosen.values() for sample in group.values()]


@pytest.mark.parametrize(("name", "k", "args", "result"), samples())
def test_core_bits(name: str, k: int, args: str, result: str) -> None:
    """When called with Rust inputs, then both precisions reproduce core bits."""
    got = getattr(helm, name)(*arguments(k, decode(args)))
    values = (got,) if isinstance(got, float) else astuple(got)
    # The stream stores promoted f32 values as f64 hex; compare their f32 bits.
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert [struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in decode(result)]
    if not isinstance(got, float):
        with pytest.raises(FrozenInstanceError):
            got.a = 0


def test_surface() -> None:
    """Given public names, stubs and runtime signatures agree and versions match."""
    stub = ast.parse((ROOT / "python/ricemath_helmholtz/__init__.pyi").read_text())
    signatures = {
        n.name: [a.arg for a in n.args.args] for n in stub.body if isinstance(n, ast.FunctionDef)
    }
    for name in helm.__all__:
        assert signatures[name] == list(inspect.signature(getattr(helm, name)).parameters)
    assert f'version = "{helm.__version__}"' in (ROOT / "Cargo.toml").read_text()
    assert len(helm.__all__) == 40
    assert len(PROTOTYPES) == 55
    assert TYPES["error_detail"].field.offset == 48
    env = dict(os.environ, RICEMATH_HELMHOLTZ_LIB="/missing/helmholtz.so")
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_helmholtz"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert process.returncode != 0
    assert "LibraryNotFoundError" in process.stderr
    assert "/missing/helmholtz.so" in process.stderr
    assert str(ROOT / "target/release") in process.stderr


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "status", "field"),
    [
        ("alpha0", [{"a1": 0, "a2": 0, "c": 1}, 0, 1], 513, "delta"),
        ("power_terms", [[], 0, -1], 1025, "tau"),
        ("surface_tension", [[], 1, -1], 1025, "t"),
        ("density_pt", [None, 1, -1, 0], 769, "t"),
        ("saturation_p", [None, -1, 1, 2, 1], 513, "p"),
    ],
)
def test_errors(suffix: str, name: str, args: list, status: int, field: str) -> None:
    """Given invalid input in each module, then C details reach the exception."""
    if args[0] is None:
        sample = next(s for s in samples() if s[0] == name + suffix)
        args = [arguments(sample[1], decode(sample[2]))[0], *args[1:]]
    with pytest.raises(helm.InvalidInputError) as caught:
        getattr(helm, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.position) == (status, field, (status >> 8) - 1)
    assert error.reason == (
        "must be finite, greater than 0 and at most t_crit"
        if name == "surface_tension"
        else "must be finite and greater than 0"
    )


@pytest.mark.parametrize(("suffix", "coefficient"), [("", 1e308), ("_f32", 3e38)])
def test_critical_surface_with_large_terms(suffix: str, coefficient: float) -> None:
    """Given finite terms, evaluating at critical temperature returns core zero."""
    terms = [{"n": coefficient, "t": 1}] * 4
    assert getattr(helm, "surface_tension" + suffix)(terms, 1, 1) == 0


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_numeric_fields_are_per_call(suffix: str) -> None:
    """Given too many terms, only marked counts survive in that call's error."""
    with pytest.raises(helm.InvalidInputError) as caught:
        getattr(helm, "surface_tension" + suffix)([{"n": 1, "t": 1}] * 65, 1, 1)
    error = caught.value
    assert (error.status, error.kind, error.kind_name) == (257, 1, "invalid_input")
    assert (error.name, error.position) == ("terms", 0)
    assert error.reason == "the array has more than 64 terms"
    assert (error.expected, error.found) == (64, 65)
    assert not hasattr(error, "index")
    with pytest.raises(helm.InvalidInputError) as next_error:
        getattr(helm, "surface_tension" + suffix)([], 1, -1)
    assert not hasattr(next_error.value, "expected")
    assert (error.expected, error.found) == (64, 65)


@pytest.mark.parametrize(
    ("kind", "exception"),
    [
        (1, helm.InvalidInputError),
        (2, helm.NoValueError),
        (3, helm.NoConvergenceError),
        (4, helm.NullPointerError),
        (5, helm.PanicError),
        (6, helm.UnknownError),
        (255, helm.UnknownError),
    ],
)
@pytest.mark.parametrize("mask", [0, 1, 2, 4, 8, 16, 31])
def test_detail_presence_bits(kind: int, exception: type[helm.HelmholtzError], mask: int) -> None:
    """Given each C kind and presence bit, copy only the marked numeric fields."""
    detail = TYPES["error_detail"]()
    detail.set, detail.field, detail.reason = mask, b"model", b"failure"
    fields = ("expected", "found", "index", "expected_value", "found_value")
    for value, field in enumerate(fields, 1):
        setattr(detail, field, value)
    with pytest.raises(exception) as caught:
        check(kind, detail)
    error = caught.value
    assert (error.status, error.kind, error.position) == (kind, kind, None)
    assert (error.name, error.reason) == ("model", "failure")
    for bit, field in enumerate(fields):
        assert hasattr(error, field) == bool(mask & (1 << bit))
        if mask & (1 << bit):
            assert getattr(error, field) == bit + 1
