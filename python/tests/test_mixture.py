"""Given the made-up mixture references of the Rust core, the Python mixture functions agree."""

import math
from pathlib import Path

import pyrmathhelmholtz as helm
import pytest
from pyrmathhelmholtz import _mixture
from test_replay import native_module

TABLE = Path(__file__).resolve().parents[2] / "tests" / "data" / "mixture.tsv"
CRIT = [(200.0, 8000.0), (300.0, 5000.0)]
X = [0.25, 0.75]
GERG = [{"beta_t": 1.25, "gamma_t": 0.875, "beta_v": 0.75, "gamma_v": 1.125}]
LJ = [{"zeta_t": -12.5, "zeta_v": 2**-16}]
IDEAL = [
    (0.5, -0.25, 2.5, (0.75, -0.5), (1.5, 2.0)),
    (-1.0, 0.5, 3.0, (-0.25, 1.5), (0.5, 1.0)),
]
RES = [(0.5, -1.25), (-0.75, -0.5)]
ORDER = ("a", "a_d", "a_t", "a_dd", "a_dt", "a_tt")
R = {"t_r": 320.0, "rho_r": 5120.0}


def table() -> dict:
    """Return reference rows by function, case, output and index."""
    rows = {}
    for line in TABLE.read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f, case, out, i, v = line.split("\t")
        rows[f, case, out, int(i)] = float(v)
    return rows


def close(a: float, b: float) -> bool:
    """Within 2^12 epsilon of the larger magnitude (the reference is a rounded 60-digit value)."""
    return abs(a - b) <= 4096 * 2**-52 * max(abs(a), abs(b)) + 1e-14


def pure() -> list:
    """Return the two pure-fluid critical points."""
    return [{"t_c": t, "rho_c": r} for t, r in CRIT]


def components() -> list:
    """Return the two made-up components of the generator."""
    return [
        {
            "critical": c,
            "ideal": {
                "a1": a1,
                "a2": a2,
                "c": c3,
                "power": [{"n": n, "t": t}],
                "planck": [{"v": v, "theta": th}],
            },
            "residual": {
                "power": [
                    {"n": r[0], "d": 1, "t": 0.5, "l": 0, "gamma": 0.0},
                    {"n": r[1], "d": 2, "t": 1.5, "l": 1, "gamma": 1.0},
                ],
            },
        }
        for c, (a1, a2, c3, (n, t), (v, th)), r in zip(pure(), IDEAL, RES, strict=True)
    ]


def departure_pairs(f: float) -> list:
    """One pair with a power term and a GERG term."""
    power = [{"n": 0.5, "d": 1, "t": 0.5, "l": 0, "gamma": 0.0}]
    gerg = [{"n": 0.375, "d": 2, "t": 1.25, "eta": 1.0, "epsilon": 0.5, "beta": 0.75, "gamma": 0.5}]
    return [{"f": f, "power": power, "gerg": gerg}]


def test_reducing_functions_agree_with_the_core_table() -> None:
    """Given the reference table, reducing_gerg and reducing_lj agree with Rust."""
    ref = table()
    for name, pairs in (("gerg", GERG), ("lj", LJ)):
        got = getattr(helm, f"reducing_{name}")(X, pure(), pairs)
        want = f"reducing_{name}"
        assert close(got.t_r, ref[want, "binary", "t_r", 0])
        assert close(got.rho_r, ref[want, "binary", "rho_r", 0])
        for i in range(2):
            assert close(got.dt_dx[i], ref[want, "binary", "dt_r", i])
            assert close(got.drho_dx[i], ref[want, "binary", "drho_r", i])


def test_mixture_alpha_agrees_with_the_core_table() -> None:
    """Given the reference table, mixture_alpha agrees with Rust."""
    ref = table()
    got = helm.mixture_alpha(X, components(), R, 0.5, 1.25)
    for part in ("ideal", "residual"):
        for k, field in enumerate(ORDER):
            val = getattr(getattr(got, part), field)
            assert close(val, ref["mixture_alpha", "binary", part, k])
    for i in range(2):
        assert close(got.ideal_dx[i], ref["mixture_alpha", "binary", "da0", i])
        assert close(got.residual_dx[i], ref["mixture_alpha", "binary", "dar", i])


def test_departure_is_zero_without_weight_and_adds_to_the_mixture_energy() -> None:
    """Given f=0, departure is zero; given f>0, it adds to mixture_alpha."""
    zero = helm.departure(X, departure_pairs(0.0), 0.5, 1.25)
    assert all(v == 0.0 for v in (*zero.dx, zero.derivs.a, zero.derivs.a_tt))
    d = helm.departure(X, departure_pairs(0.5), 0.5, 1.25)
    assert d.derivs.a != 0.0
    plain = helm.mixture_alpha(X, components(), R, 0.5, 1.25)
    full = helm.mixture_alpha_departure(X, components(), R, 0.5, 1.25, departure_pairs(0.5))
    assert plain.ideal == full.ideal
    assert close(full.residual.a - plain.residual.a, d.derivs.a)
    assert close(full.residual.a_dt - plain.residual.a_dt, d.derivs.a_dt)


def test_single_precision_forms_follow_double() -> None:
    """Given the f32 forms, their values agree with f64 within single precision."""
    a = helm.mixture_alpha(X, components(), R, 0.5, 1.25)
    b = helm.mixture_alpha_f32(X, components(), R, 0.5, 1.25)
    assert math.isclose(a.residual.a, b.residual.a, rel_tol=1e-4)
    g = helm.reducing_gerg_f32(X, pure(), GERG)
    assert math.isclose(g.t_r, helm.reducing_gerg(X, pure(), GERG).t_r, rel_tol=1e-4)
    pairs = departure_pairs(0.5)
    d = helm.departure_f32(X, pairs, 0.5, 1.25)
    assert math.isclose(d.derivs.a, helm.departure(X, pairs, 0.5, 1.25).derivs.a, rel_tol=1e-4)


def test_bad_input_raises_the_library_error() -> None:
    """Given a negative delta, mixture_alpha raises InvalidInputError."""
    with pytest.raises(helm.InvalidInputError):
        helm.mixture_alpha(X, components(), R, -1.0, 1.25)


def test_pyo3_mixture_matches_ctypes_when_built() -> None:
    """Given the pyo3 module, mixture functions match ctypes in both precisions."""
    native = native_module()
    cases = [
        ("reducing_gerg", (X, pure(), GERG)),
        ("reducing_lj", (X, pure(), LJ)),
        ("mixture_alpha", (X, components(), R, 0.5, 1.25)),
        ("mixture_alpha_departure", (X, components(), R, 0.5, 1.25, departure_pairs(0.5))),
        ("departure", (X, departure_pairs(0.5), 0.5, 1.25)),
    ]
    for base, args in cases:
        for suffix in ("", "_f32"):
            name = base + suffix
            got = getattr(native, name)(*args)
            want = getattr(_mixture, name)(*args)
            assert repr(got) == repr(want), name
