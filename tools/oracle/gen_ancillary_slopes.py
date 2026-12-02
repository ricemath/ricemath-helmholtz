"""Generate ancillary slopes with independent O, S, X and numpy tolerance routes."""

import argparse
import importlib
import math
import platform
import sys
from collections.abc import Callable
from datetime import date
from pathlib import Path
from typing import Any

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
KINDS = (
    "surface_tension",
    "surface_tension_dt",
    "ancillary_pressure_dt",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density_dt",
)
# Oracle packages are runtime dependencies in the owner's separate environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
SETS = {code: [(float(n), float(e)) for n, e in F.ancillary_set(code)] for code in (1, 2, 3)}
SETS.update({4: [(0.125, 1.25), (-0.03125, 2.5)], 5: [(0.25, 0.75)]})
# The numeric backend is either mpmath or a numpy scalar, with backend-specific operators.
Scalar = Any


def value(kind: int, ts: list, state: tuple, exp: Callable[[Scalar], Scalar]) -> Scalar:
    """Evaluate value functions only (shared by S and X, never by the formula route)."""
    tc, xc, t = state
    s = sum(n * ((tc - t) / tc) ** e for n, e in ts)
    if kind < 2:
        return s
    if kind == 2:
        return xc * exp(tc / t * s)
    if kind == 3:
        return xc * (1 + s)
    return xc * exp(s)


def formula(kind: int, ts: list, state: tuple, exp: Callable[[Scalar], Scalar]) -> Scalar:
    """Evaluate O or the typed numpy mirror, preserving the Rust operation order."""
    tc, xc, t = state
    theta = (tc - t) / tc
    s, s1 = t * 0, t * 0
    for n, e in ts:
        s = s + n * theta**e
        if kind:
            s1 = s1 + n * e * theta ** (e - 1)
    if kind == 0:
        return s
    if kind == 1:
        return -s1 / tc
    if kind == 2:
        return xc * exp(tc / t * s) * (tc / t) * (-s1 / tc - s / t)
    if kind == 3:
        return -xc * s1 / tc
    return -xc * exp(s) * s1 / tc


parser = argparse.ArgumentParser()
parser.add_argument("--date", required=True)
day = date.fromisoformat(parser.parse_args().date)
with mp.workdps(60):
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        result = []
        for kind, name in enumerate(KINDS):
            for code in (4, 5) if kind < 2 else (1, 2, 3):
                ts = [(mp.mpf(n), mp.mpf(e)) for n, e in SETS[code]]
                for ratio in np.linspace(0.3, 1.0, 20 if kind < 2 else 14):
                    tc, xc, t = map(mp.mpf, (400.0, 5000.0, float(typ(400 * ratio))))
                    if kind and t == tc and any(e < 1 for _, e in ts):
                        result.append((name, [code, tc, xc, t], "NoValue", 0, 1, 16, "-"))
                        continue
                    o = formula(kind, ts, (tc, xc, t), mp.exp)
                    with mp.workdps(110):
                        s = (
                            value(kind, ts, (tc, xc, t), mp.exp)
                            if not kind
                            else mp.diff(
                                lambda x, k=kind, terms=ts, c=tc, y=xc: value(
                                    k, terms, (c, y, x), mp.exp
                                ),
                                t,
                                addprec=300,
                            )
                        )
                    scale = abs(o) + sum(
                        abs(formula(kind, [term], (tc, xc, t), mp.exp)) for term in ts
                    )
                    scale = max(scale, mp.mpf(1))
                    assert abs(o - s) <= mp.mpf("1e-30") * scale
                    mirror = formula(
                        kind, [(typ(n), typ(e)) for n, e in ts], (typ(tc), typ(xc), typ(t)), np.exp
                    )
                    units = float(
                        abs(mp.mpf(float(mirror)) - o) / (float(np.finfo(typ).eps) * scale)
                    )
                    k = 2 ** math.ceil(math.log2(max(16, 4 * units)))
                    h = float(t) * 1e-6
                    args = (kind, SETS[code])
                    x = (
                        value(*args, (float(tc), float(xc), float(t)), np.exp)
                        if not kind
                        else (
                            value(*args, (float(tc), float(xc), float(t) + h), np.exp)
                            - value(*args, (float(tc), float(xc), float(t) - h), np.exp)
                        )
                        / (2 * h)
                    )
                    if (t == tc and kind) or abs(x - float(o)) > 1e-9 * float(scale):
                        x = "-"
                    result.append((name, [code, tc, xc, t], "-", o, scale, k, x))
            for args, error in (
                ([6, 0, 0, 0], "InvalidInput:n"),
                ([7, 0, 0, 0], "InvalidInput:t"),
                ([4, 0, 0, 0], "InvalidInput:t_crit"),
                ([4, 400, 5000, 0], "InvalidInput:t"),
                ([4, 400, 5000, 401], "InvalidInput:t"),
            ):
                result.append((name, args, error, 0, 1, 16, "-"))
            if kind >= 2:
                error = "InvalidInput:p_crit" if kind == 2 else "InvalidInput:rho_crit"
                result.append((name, [4, 400, 0, 0], error, 0, 1, 16, "-"))
        lines = [
            (
                f"# generator: tools/oracle/gen_ancillary_slopes.py 1.0; date {day}; "
                f"python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}"
            ),
            (
                f"# type {np.dtype(typ).name}; eps={np.finfo(typ).eps}; "
                "O formulas 60 digits; S diff 110 digits; X value loop / central "
                "difference; k from numpy mirror; |y-o| <= k eps scale; made-up sets only"
            ),
            "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup",
        ]
        for name, args, error, o, scale, k, x in result:
            fields = [str(float(v)) for v in args] + ["-"] * (7 - len(args))
            lines.append(
                "\t".join(
                    [
                        name,
                        *fields,
                        error,
                        str(float(o)),
                        str(float(scale)),
                        str(k),
                        str(x),
                        "-",
                        "-",
                    ]
                )
            )
        (ROOT / f"tests/data/ancillary_slopes{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8"
        )
