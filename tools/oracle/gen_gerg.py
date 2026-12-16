"""Generate GERG-2008 exponential-Gaussian references and measured float bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
Number = Any
# (n, d, t, eta, epsilon, beta, gamma): made up, no real fluid.
TERMS = [(0.75, 1, 0.5, 1.0, 0.5, 0.25, 0.5), (-0.25, 3, 1.75, 0.5, 0.5, 2.0, 0.5)]
ORDERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)]
POINTS = [(0, 1), (0.3, 0.4), (1, 1), (2.2, 2.5)]


def oracle(term: tuple, delta: Number, tau: Number) -> list:
    """Differentiate only the defining value at 60 digits (route O)."""
    n, d, t, eta, eps, beta, gamma = term

    def value(x: Number, y: Number) -> Number:
        return n * x**d * y**t * mp.exp(-eta * (x - eps) ** 2 - beta * (x - gamma))

    # mp.diff leaves rounding noise where a derivative is exactly zero (delta = 0).
    raw = [mp.diff(value, (delta, tau), order) for order in ORDERS]
    return [mp.mpf(0) if abs(v) < mp.mpf("1e-50") else v for v in raw]


def measured(term: tuple, delta: float, tau: float, c: type) -> list:
    """Mirror the order of operations of the Rust code in the given precision."""
    n, d, t, eta, eps, beta, gamma = term
    n, t, eta, eps, beta, gamma = (c(v) for v in (n, t, eta, eps, beta, gamma))
    x, y, dc, one, two = c(delta), c(tau), c(d), c(1), c(2)
    de = x - eps
    w = -(two * eta * de) - beta
    f = n * np.power(y, t) * np.exp(-(eta * de * de) - beta * (x - gamma))
    dd, dd1 = x**d, x ** (d - 1)
    d2 = dc * c(d - 1) * x ** (d - 2) if d >= 2 else c(0)
    a = f * dd
    a_d = f * (dc * dd1 + dd * w)
    a_dd = f * (d2 + two * dc * dd1 * w + dd * (w * w - two * eta))
    return [a, a_d, t * a / y, a_dd, t * a_d / y, t * (t - one) * a / (y * y)]


def route_x(term: tuple, delta: float, tau: float) -> list:
    """Apply the float64 product rule to three separate factors (route X)."""
    n, d, t, eta, eps, beta, gamma = term
    x, y = np.float64(delta), np.float64(tau)
    p = x**d
    pd = d * x ** (d - 1)
    pdd = d * (d - 1) * x ** (d - 2) if d >= 2 else 0.0
    g = np.exp(-eta * (x - eps) ** 2)
    gd = -2 * eta * (x - eps) * g
    gdd = -2 * eta * g - 2 * eta * (x - eps) * gd
    e = np.exp(-beta * (x - gamma))
    u, ud = g * e, gd * e - beta * g * e
    udd = gdd * e - 2 * beta * gd * e + beta**2 * g * e
    a, ad, add = n * p * u, n * (pd * u + p * ud), n * (pdd * u + 2 * pd * ud + p * udd)
    h, ht, htt = y**t, t * y ** (t - 1), t * (t - 1) * y ** (t - 2)
    return [a * h, ad * h, a * ht, add * h, ad * ht, a * htt]


def records(dtype: type) -> list:
    """Collect oracle values, component scales, mirror errors and route X."""
    pending = []
    for code, terms in enumerate(([TERMS[0]], [TERMS[1]], TERMS), 1):
        for delta, tau in POINTS:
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
                    message = f"route X disagrees: {code=} {x=} {y=} {out=} {o=} {xv=}"
                    raise RuntimeError(message)
                row = ["gerg_terms", code, x, y, "-", 0, out, "-", float(o)]
                pending.append((row, scale, err, xv))
    return pending


@mp.workdps(60)
def main() -> None:
    """Write both precisions with power-of-two bounds measured per output."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        pending = records(dtype)
        bounds = [
            2 ** math.ceil(math.log2(max(16, 4 * max(p[2] for p in pending if p[0][6] == out))))
            for out in range(6)
        ]
        rows = [[*row, scale, bounds[row[6]], xv] for row, scale, _, xv in pending]
        header = (
            f"# generator: gen_gerg.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}\n"
            "# source of the term form: Kunz and Wagner 2012 (GERG-2008), as recalled, not read; "
            "O mp.diff 60 digits; X numpy float64 product rule, 1e-9 scale; "
            "bound k eps scale (relative), k >=16 and >=4x mirror error; made-up coefficients\n"
            "function\tcode\tdelta\ttau\t-\t-\tout\terror\to\tscale\tk\tx\n"
        )
        body = "".join(
            "\t".join(v if isinstance(v, str) else f"{float(v):.17g}" for v in row) + "\n"
            for row in rows
        )
        path = HERE.parent.parent / "tests" / "data" / f"gerg_terms{suffix}.tsv"
        path.write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
