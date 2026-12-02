"""Generate double-exponential references and measured float-mirror bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
M = importlib.import_module("mirror")
Number = Any
TERMS = [(0.75, 1, -0.5, 1, 0.5, 1, 0.25), (-0.25, 2, 1.25, 2, 0.25, 3, 0.5)]
ORDERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)]


def oracle(term: tuple, delta: Number, tau: Number) -> list:
    """Differentiate only the defining value at 60 digits (route O)."""
    n, d, t, ld, gd, lt, gt = term

    def value(x: Number, y: Number) -> Number:
        return n * x**d * y**t * mp.exp(-gd * x**ld) * mp.exp(-gt * y**lt)

    return [mp.diff(value, (delta, tau), order) for order in ORDERS]


def measured(term: tuple, delta: Number, tau: Number, dtype: type) -> list:
    """Mirror the expanded density factor and temperature product rule."""
    m, c = M.Mirror(dtype), dtype
    n, d, t, ld, gd, lt, gt = term
    delta, tau, t, gt, lt = (c(v) for v in (delta, tau, t, gt, lt))
    p = m.power_one((n, d, 0, ld, gd), delta, tau)
    g = np.power(tau, t) * np.exp(-gt * np.power(tau, lt))
    u = t / tau - gt * lt * np.power(tau, lt - c(1))
    g_t = g * u
    g_tt = g * (u * u - t / (tau * tau) - gt * lt * (lt - c(1)) * np.power(tau, lt - c(2)))
    return [p[0] * g, p[1] * g, p[0] * g_t, p[3] * g, p[1] * g_t, p[0] * g_tt]


def route_x(term: tuple, delta: float, tau: float) -> list:
    """Apply float64 product rules directly to three density factors (route X)."""
    n, d, t, ld, gd, lt, gt = term
    x, y = np.float64(delta), np.float64(tau)
    p = x**d
    pd = d * x ** (d - 1)
    pdd = d * (d - 1) * x ** (d - 2) if d >= 2 else 0.0
    e = np.exp(-gd * x**ld)
    ed = -gd * ld * x ** (ld - 1) * e
    edd = (gd * ld * x ** (ld - 1)) ** 2 * e
    if ld >= 2:
        edd -= gd * ld * (ld - 1) * x ** (ld - 2) * e
    h, ht = y**t, t * y ** (t - 1)
    htt = t * (t - 1) * y ** (t - 2)
    q = np.exp(-gt * y**lt)
    qt = -gt * lt * y ** (lt - 1) * q
    qtt = ((gt * lt * y ** (lt - 1)) ** 2 - gt * lt * (lt - 1) * y ** (lt - 2)) * q
    a, ad, add = n * p * e, n * (pd * e + p * ed), n * (pdd * e + 2 * pd * ed + p * edd)
    g, gtau, gtt = h * q, ht * q + h * qt, htt * q + 2 * ht * qt + h * qtt
    return [a * g, ad * g, a * gtau, add * g, ad * gtau, a * gtt]


def records(dtype: type) -> list:
    """Collect oracle values, component scales, mirror errors and route X."""
    pending = []
    for code, terms in enumerate(([TERMS[0]], [TERMS[1]], TERMS), 1):
        for delta, tau in ((0, 1), (0.3, 0.4), (1, 1), (2.2, 2.5)):
            x, y = (float(np.float32(v)) for v in (delta, tau))
            parts = [oracle(term, mp.mpf(x), mp.mpf(y)) for term in terms]
            mirror = [measured(term, x, y, dtype) for term in terms]
            independent = [route_x(term, x, y) for term in terms]
            for out in range(6):
                o = sum(p[out] for p in parts)
                scale = float(abs(o) + sum(abs(p[out]) for p in parts))
                got = dtype(0)
                for p in mirror:
                    got = got + p[out]
                err = abs(float(got) - float(o)) / (np.finfo(dtype).eps * scale) if scale else 0
                xv = sum(p[out] for p in independent)
                if abs(xv - float(o)) > 1e-9 * scale:
                    message = f"route X disagrees: {code=} {x=} {y=} {out=} {o=} {xv=} {scale=}"
                    raise RuntimeError(message)
                pending.append(
                    (["double_exp_terms", code, "-", x, y, 0, out, "-", float(o)], scale, err, xv)
                )
    return pending


def main() -> None:
    """Write both precisions with power-of-two bounds measured per output."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        pending = records(dtype)
        bounds = [
            2 ** math.ceil(math.log2(max(16, 4 * max(p[2] for p in pending if p[0][6] == out))))
            for out in range(6)
        ]
        rows = [[*row, scale, bounds[row[6]], xv] for row, scale, _, xv in pending]
        rows.extend(
            ["double_exp_terms", 1, field, 1, 1, 0, 0, f"InvalidInput:{field}", "-", "-", "-", "-"]
            for field in ("n", "d", "ld", "gd", "lt", "gt")
        )
        header = (
            f"# generator: gen_double_exp.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
            "# O mp.diff 60 digits; X numpy float64 product rule, 1e-9 scale; "
            "k per output/type >=16 and >=4x mirror error; bound k eps scale; "
            "scale=abs(o)+sum(abs(term derivative)); f32 skipped=0; made-up coefficients\n"
            "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n"
        )
        body = "".join(
            "\t".join(v if isinstance(v, str) else f"{float(v):.17g}" for v in row) + "\n"
            for row in rows
        )
        (HERE.parent.parent / "tests" / "data" / f"double_exp{suffix}.tsv").write_text(
            header + body, encoding="utf-8"
        )


if __name__ == "__main__":
    main()
