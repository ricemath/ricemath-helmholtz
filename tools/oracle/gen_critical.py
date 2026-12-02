"""Generate spinodal and critical references; O: 60 digits, S: value-only diff at 110 digits."""

from __future__ import annotations

import argparse
import importlib
import itertools
import math
import pathlib
import sys
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import SupportsFloat

import numpy as np

# These oracle-only packages have no static types in the gate environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
optimize = importlib.import_module("scipy.optimize")
MPNumber = Any

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
OUT = HERE.parent.parent / "tests" / "data"
CACHE: dict = {}


def stiffness(fl: dict, t: MPNumber, rho: MPNumber, *, independent: bool = False) -> MPNumber:
    """Evaluate stiffness using derivative formulas or independent value-only derivatives."""
    d, tau = rho / fl["rho_red"], fl["t_red"] / t
    if independent:

        def value(x: MPNumber) -> MPNumber:
            return F.alphar_value(fl, x, tau)

        return 1 + 2 * d * mp.diff(value, d) + d * d * mp.diff(value, d, 2)
    r = F.alphar_o(fl, d, tau)[0]
    return 1 + 2 * d * r[1] + d * d * r[3]


def mirror(fl: dict, temp: float, dtype: type) -> tuple:
    """Mirror logarithmic scans, golden minimization, and spinodal bisection in numpy."""
    m = M.Mirror(dtype)
    c, eps = m.c, np.finfo(dtype).eps
    t = c(temp)

    def slope(rho: np.floating) -> np.floating:
        d = rho / c(fl["rho_red"])
        r = m.alphar(fl, d, c(fl["t_red"]) / t)
        return c(1) + c(2) * d * r[1] + d * d * r[3]

    grid = [c(fl["rho_max"]) * np.exp(c(-40 * math.log(2)) * c(i / 512)) for i in range(513)]
    vals = [slope(rho) for rho in grid]
    j = int(np.argmin(vals))
    lo, hi = grid[min(j + 1, 512)], grid[max(j - 1, 0)]
    g = c(0.6180339887498949)
    a, b = hi - g * (hi - lo), lo + g * (hi - lo)
    sa, sb = slope(a), slope(b)
    for _ in range(200):
        if hi - lo <= c(4) * eps * a:
            break
        if sa < sb:
            hi, b, sb = b, a, sa
            a = hi - g * (hi - lo)
            sa = slope(a)
        else:
            lo, a, sa = a, b, sb
            b = lo + g * (hi - lo)
            sb = slope(b)
    rho, minimum = (a, sa) if sa < sb else (b, sb)
    return rho, minimum, roots_of(grid, vals, slope, c, eps)


def roots_of(
    grid: list[np.floating],
    vals: list[np.floating],
    slope: Callable[[np.floating], np.floating],
    c: Callable[[float], np.floating],
    eps: np.floating,
) -> list[np.floating]:
    """Bisect the first sign change from either end of the scan."""
    roots = []
    for indices in (range(512, 0, -1), range(512)):
        for i in indices:
            j = i - 1 if i > 0 and indices.step < 0 else i + 1
            a, b, sa, sb = grid[i], grid[j], vals[i], vals[j]
            if sa * sb > 0:
                continue
            mid = a
            for _ in range(200):
                mid = a + (b - a) * c(0.5)
                sm = slope(mid)
                if sm == 0 or abs(b - a) <= c(4) * eps * mid:
                    break
                if (sm < 0) == (sa < 0):
                    a, sa = mid, sm
                else:
                    b = mid
            roots.append(mid)
            break
    return roots


def references(code: int) -> tuple[dict, list[list[Any]]]:
    """Build oracle rows and independently verify every defining equation."""
    fl = F.fluid(code)
    with mp.workdps(60):
        crit = F.critical_point(fl)
        tc, rc, pc = (crit[k] for k in ("t_crit", "rho_crit", "p_crit"))
        rows = []
        for ratio in ("0.5", "0.6", "0.7", "0.8", "0.9", "0.95", "0.99", "0.995"):
            t = F.f32(tc * mp.mpf(ratio))
            grid = [fl["rho_max"] * mp.mpf(2) ** (-mp.mpf(40) * i / 512) for i in range(513)]
            roots = [
                mp.findroot(lambda rho, temp=t: stiffness(fl, temp, rho), (a, b))
                for a, b in itertools.pairwise(grid)
                if stiffness(fl, t, a) * stiffness(fl, t, b) < 0
            ]
            for out, rho in enumerate((min(roots), max(roots))):
                rows.append(["spinodal_densities", code, ratio, t, 0, 0, out, "-", rho])
        for low, high in (("0.8", "1.2"), ("0.5", "2")):
            for out, value in enumerate((tc, rc, pc)):
                rows.append(
                    [
                        "critical_point",
                        code,
                        1,
                        0,
                        F.f32(tc * mp.mpf(low)),
                        F.f32(tc * mp.mpf(high)),
                        out,
                        "-",
                        value,
                    ]
                )
    verify(fl, rows, tc, rc)
    return fl, rows


def verify(fl: dict, rows: list, tc: MPNumber, rc: MPNumber) -> None:
    """Check roots independently at 110 digits."""
    with mp.workdps(110):

        def s(t: MPNumber, rho: MPNumber) -> MPNumber:
            return stiffness(fl, t, rho, independent=True)

        ts, rs = mp.findroot(lambda t, rho: (s(t, rho), mp.diff(lambda r: s(t, r), rho)), (tc, rc))
        if max(abs(ts / tc - 1), abs(rs / rc - 1)) > mp.mpf("1e-30"):
            message = "route S critical mismatch"
            raise RuntimeError(message)
        for row in rows[:16]:
            if abs(s(row[3], row[8])) > mp.mpf("1e-30"):
                message = "route S spinodal mismatch"
                raise RuntimeError(message)


def measured(fl: dict, row: list, dtype: type) -> float:
    """Evaluate the numpy mirror, without calling the crate."""
    if row[0] == "spinodal_densities":
        return float(mirror(fl, row[3], dtype)[2][row[6]])
    key = (id(fl), dtype, float(row[4]), float(row[5]))
    if key in CACHE:
        return float(CACHE[key][row[6]])
    c = dtype
    lo, hi = c(float(row[4])), c(float(row[5]))
    sl = mirror(fl, lo, dtype)[1]
    t, rho = lo, c(0)
    for _ in range(200):
        t = lo + (hi - lo) * c(0.5)
        rho, sm, _ = mirror(fl, t, dtype)
        if sm == 0 or hi - lo <= c(4) * np.finfo(dtype).eps * t:
            break
        if (sm < 0) == (sl < 0):
            lo, sl = t, sm
        else:
            hi = t
    d = rho / c(float(fl["rho_red"]))
    r = M.Mirror(dtype).alphar(fl, d, c(float(fl["t_red"])) / t)
    p = rho * c(float(fl["r"])) * t * (c(1) + d * r[1])
    CACHE[key] = (t, rho, p)
    return float(CACHE[key][row[6]])


def route_x(fl: dict, row: list) -> float:
    """Independent scipy roots with numpy float64 derivative evaluation."""
    m = M.Mirror(np.float64)

    def slope(t: float, rho: float) -> float:
        d = rho / float(fl["rho_red"])
        r = m.alphar(fl, np.float64(d), np.float64(float(fl["t_red"]) / t))
        return 1 + 2 * d * r[1] + d * d * r[3]

    if row[0] == "spinodal_densities":
        rho = float(row[8])
        return optimize.brentq(lambda r: slope(float(row[3]), r), rho * 0.999, rho * 1.001)
    crit = F.critical_point(fl)

    def equations(v: tuple) -> tuple:
        t, rho = v
        h = rho * 1e-5
        return slope(t, rho), (slope(t, rho + h) - slope(t, rho - h)) / (2 * h) * rho

    t, rho = optimize.root(equations, (float(crit["t_crit"]), float(crit["rho_crit"])), tol=1e-11).x
    d = rho / float(fl["rho_red"])
    r = m.alphar(fl, np.float64(d), np.float64(float(fl["t_red"]) / t))
    return float((t, rho, rho * float(fl["r"]) * t * (1 + d * r[1]))[row[6]])


def main() -> None:
    """Write both typed tables with measured power-of-two bounds and route X values."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    tables = [(code, *references(code)) for code in F.FLUID]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines, pending = [], []
        for code, fl, rows in tables:
            for row in rows:
                value, scale = float(row[8]), abs(float(row[8]))
                eps = np.finfo(dtype).eps
                noise = math.sqrt(eps) if row[0] == "critical_point" and row[6] == 1 else eps
                err = abs(measured(fl, row, dtype) - value) / (noise * scale)
                pending.append((row, scale, err, route_x(fl, row)))
            tc = float(rows[16][8])
            for fun, t, lo, hi, error in (
                ("spinodal_densities", 1.1 * tc, 0, 0, "NoValue"),
                ("spinodal_densities", 0, 0, 0, "InvalidInput:t"),
                ("critical_point", 0, 1.1 * tc, 1.2 * tc, "NoValue"),
                ("critical_point", 0, tc, tc, "InvalidInput:t_hi"),
            ):
                lines.append([fun, code, 0, t, lo, hi, 0, error, "-", "-", "-", "-"])
        k = 2 ** math.ceil(math.log2(max(16, 4 * max(item[2] for item in pending))))
        lines[:0] = [[*row, scale, k, x] for row, scale, _, x in pending]
        header = (
            f"# generator: gen_critical.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}\n"
            f"# O 60 digits; S mp.diff 110 digits; X scipy roots and numpy float64; "
            f"k={k} measured per type, >=4x mirror error; bound k eps scale, "
            "critical rho k sqrt(eps) scale; scale=abs(o)\n"
            "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n"
        )

        def fmt(value: str | SupportsFloat) -> str:
            return value if isinstance(value, str) else f"{float(value):.17g}"

        (OUT / f"critical{suffix}.tsv").write_text(
            header + "".join("\t".join(map(fmt, row)) + "\n" for row in lines), encoding="utf-8"
        )


if __name__ == "__main__":
    main()
