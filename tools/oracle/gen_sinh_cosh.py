"""Generate made-up sinh/cosh references and measured float-mirror bounds."""

import argparse
import importlib
import math
import pathlib
import sys
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
MPNumber = Any
SETS = (
    (((1.5, 0.01), (-0.25, 2.0)), ((0.75, 0.5), (0.125, 40.0))),
    (((0.5, 40.0), (2.0, 0.25)), ((-0.5, 0.01), (1.25, 2.0))),
)
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def reference(terms: tuple, tau: float) -> tuple:
    """Differentiate the defining value at 60 digits; scale by term magnitudes."""
    with mp.workdps(60):
        t = mp.mpf(tau)
        pieces = []
        for kind, group in enumerate(terms):
            for raw_v, raw_theta in group:
                v, theta = mp.mpf(float(raw_v)), mp.mpf(float(raw_theta))

                def value(
                    z: MPNumber, v: MPNumber = v, theta: MPNumber = theta, kind: int = kind
                ) -> MPNumber:
                    return (
                        v * mp.log(mp.sinh(theta * z))
                        if kind == 0
                        else -v * mp.log(mp.cosh(theta * z))
                    )

                pieces.append([mp.diff(value, t, order) for order in range(3)])
        values = [sum(p[i] for p in pieces) for i in range(3)]
        scales = [abs(values[i]) + sum(abs(p[i]) for p in pieces) for i in range(3)]
        return [float(v) for v in values], [float(s) for s in scales]


def mirror(terms: tuple, tau: float, dtype: type) -> list:
    """Evaluate the specified q/m method in the requested floating-point type."""
    c = dtype
    a, at, att = c(0), c(0), c(0)
    for kind, group in enumerate(terms):
        for raw_v, raw_theta in group:
            v, theta = c(raw_v), c(raw_theta)
            x = theta * c(tau)
            q, m = np.exp(-c(2) * x), np.expm1(-c(2) * x)
            if kind == 0:
                log = np.log(-m) if c(2) * x <= c(math.log(2)) else np.log1p(-q)
                a = a + v * (x + log - c(math.log(2)))
                at = at + v * theta * ((c(1) + q) / -m)
                att = att - v * theta * theta * (c(4) * q / (m * m))
            else:
                a = a - v * (x + np.log1p(q) - c(math.log(2)))
                at = at - v * theta * (-m / (c(1) + q))
                att = att - v * theta * theta * (c(4) * q / ((c(1) + q) * (c(1) + q)))
    return [float(a), float(at), float(att)]


def route_x(terms: tuple, tau: float) -> list:
    """Use float64 textbook hyperbolic forms, with logaddexp for log cosh."""
    result = np.zeros(3)
    for kind, group in enumerate(terms):
        for raw_v, raw_theta in group:
            v, theta = float(raw_v), float(raw_theta)
            x = theta * tau
            if kind == 0:
                with np.errstate(over="ignore"):
                    result += [
                        v * (np.log(np.sinh(x / 2)) + np.logaddexp(x / 2, -x / 2)),
                        v * theta / np.tanh(x),
                        -v * theta**2 / np.sinh(x) ** 2,
                    ]
            else:
                result += [
                    -v * (np.logaddexp(x, -x) - math.log(2)),
                    -v * theta * np.tanh(x),
                    -v * theta**2 * (1 - np.tanh(x) ** 2),
                ]
    return list(result)


def main() -> None:
    """Write tables; select each output's k from the mirror, never the crate."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        pending = []
        worst = [0.0] * 3
        for code, source in enumerate(SETS, 1):
            terms = tuple(tuple((dtype(v), dtype(th)) for v, th in g) for g in source)
            for raw_tau in (0.05, 0.3, 1.0, 2.5, 20.0):
                tau = float(dtype(raw_tau))
                values, scales = reference(terms, tau)
                measured, xs = mirror(terms, tau, dtype), route_x(terms, tau)
                for out, (o, scale, y, x) in enumerate(
                    zip(values, scales, measured, xs, strict=True)
                ):
                    assert math.isfinite(x)
                    assert abs(x - o) <= 1e-9 * scale
                    worst[out] = max(worst[out], abs(y - o) / (np.finfo(dtype).eps * scale))
                    pending.append(["sinh_cosh_terms", code, 0, tau, 0, 0, out, "-", o, scale, x])
        factors = [2 ** math.ceil(math.log2(max(16, 4 * e))) for e in worst]
        rows = [[*r[:-1], factors[r[6]], r[-1]] for r in pending]
        for code, tau, error in (
            (3, 1, "InvalidInput:v"),
            (4, 1, "InvalidInput:theta"),
            (5, 1, "InvalidInput:v"),
            (6, 1, "InvalidInput:theta"),
            (1, 0, "InvalidInput:tau"),
            (7, np.finfo(dtype).max, "NoValue"),
        ):
            rows.append(["sinh_cosh_terms", code, 0, tau, 0, 0, 0, error, "-", "-", "-", "-"])
        header = (
            f"# generator: gen_sinh_cosh.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
            "# O 60 digits log(sinh), log(cosh), mp.diff; X numpy textbook float64; "
            "k per output >=16 and >=4x mirror error, power of two; bound k eps scale; "
            "scale=abs(o)+sum(abs(term)); f32 underflow/no-value/1% exclusions: 0\n"
            "# fluid encodes made-up set/error case; t is tau; out: 0=a, 1=a_t, 2=a_tt\n"
            "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n"
        )
        body = "".join(
            "\t".join(v if isinstance(v, str) else f"{float(v):.17g}" for v in row) + "\n"
            for row in rows
        )
        (OUT / f"sinh_cosh{suffix}.tsv").write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
