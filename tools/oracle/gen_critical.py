"""Generate spinodal references: O at 60 digits, independent S at 110 digits."""

from __future__ import annotations

import argparse
import importlib
import itertools
import math
import pathlib
import sys
from typing import TYPE_CHECKING, Any

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
optimize = importlib.import_module("scipy.optimize")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
MPNumber = Any
OUT = HERE.parent.parent / "tests" / "data"


def stiffness(fl: dict, t: MPNumber, rho: MPNumber, *, independent: bool = False) -> MPNumber:
    """Evaluate formulas or independent value-only derivatives."""
    d, tau = rho / fl["rho_red"], fl["t_red"] / t
    if independent:

        def value(x: MPNumber) -> MPNumber:
            return F.alphar_value(fl, x, tau)

        return 1 + 2 * d * mp.diff(value, d) + d * d * mp.diff(value, d, 2)
    r = F.alphar_o(fl, d, tau)[0]
    return 1 + 2 * d * r[1] + d * d * r[3]


def bisect(grid: list, slope: Callable, c: Callable, eps: float) -> list:
    """Find the first bracket from each end and bisect to 4 eps rho."""
    roots = []
    for points in (grid[::-1], grid):
        for pair in itertools.pairwise(points):
            a, b = pair
            sa, sb = slope(a), slope(b)
            if 0 in (sa, sb):
                roots.append(a if sa == 0 else b)
                break
            if (sa < 0) == (sb < 0):
                continue
            for _ in range(200):
                mid = a + (b - a) * c(0.5)
                sm = slope(mid)
                if abs(b - a) <= c(4) * eps * mid or sm == 0:
                    roots.append(mid)
                    break
                if (sm < 0) == (sa < 0):
                    a, sa = mid, sm
                else:
                    b = mid
            break
    return roots


def references(code: int) -> tuple:
    """Find O roots and check the independent S residuals."""
    fl, rows = F.fluid(code), []
    with mp.workdps(60):
        tc = F.critical_point(fl)["t_crit"]
        for ratio in ("0.5", "0.6", "0.7", "0.8", "0.9", "0.95", "0.99", "0.995"):
            t = F.f32(tc * mp.mpf(ratio))
            grid = [fl["rho_max"] * mp.mpf(2) ** (-mp.mpf(40) * i / 512) for i in range(513)]
            roots = [
                mp.findroot(lambda r, temp=t: stiffness(fl, temp, r), (a, b))
                for a, b in itertools.pairwise(grid)
                if stiffness(fl, t, a) * stiffness(fl, t, b) < 0
            ]
            for out, rho in enumerate((min(roots), max(roots))):
                with mp.workdps(110):
                    if abs(stiffness(fl, t, rho, independent=True)) > mp.mpf("1e-30"):
                        message = "route S spinodal mismatch"
                        raise RuntimeError(message)
                rows.append(["spinodal_densities", code, ratio, t, 0, 0, out, "-", rho])
    return fl, rows, tc


def measured(fl: dict, t: MPNumber, dtype: type) -> list:
    """Mirror the Rust scan and bisection using numpy arithmetic."""
    m, c = M.Mirror(dtype), dtype

    def slope(rho: MPNumber) -> MPNumber:
        d = rho / c(fl["rho_red"])
        r = m.alphar(fl, d, c(fl["t_red"]) / c(t))
        return c(1) + c(2) * d * r[1] + d * d * r[3]

    grid = [c(fl["rho_max"]) * np.exp(c(-40 * math.log(2)) * c(i / 512)) for i in range(513)]
    return bisect(grid, slope, c, float(np.finfo(dtype).eps))


def route_x(fl: dict, row: list) -> float:
    """Solve with scipy Brent and independent float64 textbook derivatives."""
    x = importlib.import_module("routex")

    def slope(rho: float) -> float:
        d = rho / float(fl["rho_red"])
        r = x.alphar(fl, d, float(fl["t_red"]) / float(row[3]))
        return 1 + 2 * d * r[1] + d * d * r[3]

    rho = float(row[8])
    return float(optimize.brentq(slope, rho * 0.999, rho * 1.001))


def main() -> None:
    """Write generated tables with per-type measured power-of-two bounds."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    tables = [(code, *references(code)) for code in F.FLUID]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        pending, errors = [], []
        for code, fl, rows, tc in tables:
            for row in rows:
                value = float(row[8])
                err = abs(float(measured(fl, row[3], dtype)[row[6]]) - value)
                err /= np.finfo(dtype).eps * abs(value)
                pending.append((row, err, route_x(fl, row)))
            for t, error in ((1.1 * float(tc), "NoValue"), (0, "InvalidInput:t")):
                errors.append(
                    ["spinodal_densities", code, 0, t, 0, 0, 0, error, "-", "-", "-", "-"]
                )
        k = 2 ** math.ceil(math.log2(max(16, 4 * max(item[1] for item in pending))))
        lines = [[*row, abs(float(row[8])), k, x] for row, _, x in pending] + errors
        header = (
            f"# generator: gen_critical.py 2.0; date {args.date}; "
            f"python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
            "# O 60 digits; S mp.diff 110 digits; X scipy Brent and float64 "
            "textbook derivatives; "
            f"k={k} per type, >=4x mirror error; bound k eps scale; scale=abs(o)\n"
            "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n"
        )
        body = "".join(
            "\t".join(v if isinstance(v, str) else f"{float(v):.17g}" for v in row) + "\n"
            for row in lines
        )
        (OUT / f"critical{suffix}.tsv").write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
