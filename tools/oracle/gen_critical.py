"""Generate spinodal and critical references; O: 60 digits, S: value-only diff at 110 digits."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
OUT = HERE.parent.parent / "tests" / "data"


def stiffness(fl: dict, t: object, rho: object, *, independent: bool = False) -> object:
    """Evaluate stiffness using derivative formulas or independent value-only derivatives."""
    d, tau = rho / fl["rho_red"], fl["t_red"] / t
    if independent:
        value = lambda x: F.alphar_value(fl, x, tau)
        return 1 + 2 * d * mp.diff(value, d) + d * d * mp.diff(value, d, 2)
    r = F.alphar_o(fl, d, tau)[0]
    return 1 + 2 * d * r[1] + d * d * r[3]


def mirror(fl: dict, temp: float, dtype: type) -> tuple:
    """Mirror logarithmic scans, golden minimization, and spinodal bisection in numpy."""
    m = M.Mirror(dtype)
    c, eps = m.c, np.finfo(dtype).eps
    t = c(temp)
    def slope(rho: object) -> object:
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
    roots = []
    for indices in (range(512, 0, -1), range(512)):
        for i in indices:
            j = i - 1 if i > 0 and indices.step < 0 else i + 1
            a, b, sa, sb = grid[i], grid[j], vals[i], vals[j]
            if sa * sb > 0:
                continue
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
    return rho, minimum, roots


def references(code: int) -> list:
    """Build oracle rows and independently verify every defining equation."""
    fl = F.fluid(code)
    with mp.workdps(60):
        crit = F.critical_point(fl)
        tc, rc, pc = (crit[k] for k in ("t_crit", "rho_crit", "p_crit"))
        rows = []
        for ratio in ("0.5", "0.6", "0.7", "0.8", "0.9", "0.95", "0.99", "0.995"):
            t = F.f32(tc * mp.mpf(ratio))
            grid = [fl["rho_max"] * mp.mpf(2) ** (-mp.mpf(40) * i / 512) for i in range(513)]
            roots = []
            for a, b in zip(grid, grid[1:], strict=False):
                if stiffness(fl, t, a) * stiffness(fl, t, b) < 0:
                    roots.append(mp.findroot(lambda rho, temp=t: stiffness(fl, temp, rho), (a, b)))
            for out, rho in enumerate((min(roots), max(roots))):
                rows.append(["spinodal_densities", code, ratio, t, 0, 0, out, "-", rho])
        for low, high in (("0.8", "1.2"), ("0.5", "2")):
            for out, value in enumerate((tc, rc, pc)):
                rows.append(["critical_point", code, 1, 0, F.f32(tc * mp.mpf(low)), F.f32(tc * mp.mpf(high)), out, "-", value])
    with mp.workdps(110):
        s = lambda t, rho: stiffness(fl, t, rho, independent=True)
        ts, rs = mp.findroot(lambda t, rho: (s(t, rho), mp.diff(lambda r: s(t, r), rho)), (tc, rc))
        if max(abs(ts / tc - 1), abs(rs / rc - 1)) > mp.mpf("1e-30"):
            raise RuntimeError("route S critical mismatch")
        for row in rows[:16]:
            if abs(s(row[3], row[8])) > mp.mpf("1e-30"):
                raise RuntimeError("route S spinodal mismatch")
    return fl, rows


def measured(fl: dict, row: list, dtype: type) -> float:
    """Evaluate the numpy mirror, without calling the crate."""
    if row[0] == "spinodal_densities":
        return float(mirror(fl, row[3], dtype)[2][row[6]])
    c = dtype
    lo, hi = c(float(row[4])), c(float(row[5]))
    sl = mirror(fl, lo, dtype)[1]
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
    return float((t, rho, p)[row[6]])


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
                pending.append((row, scale, err, measured(fl, row, np.float64)))
            tc = float(rows[16][8])
            for fun, t, lo, hi, error in (
                ("spinodal_densities", 1.1 * tc, 0, 0, "NoValue"),
                ("spinodal_densities", 0, 0, 0, "InvalidInput:t"),
                ("critical_point", 0, 1.1 * tc, 1.2 * tc, "NoValue"),
                ("critical_point", 0, tc, tc, "InvalidInput:t_hi"),
            ):
                lines.append([fun, code, 0, t, lo, hi, 0, error, "-", "-", "-", "-"])
        k = 2 ** math.ceil(math.log2(max(16, 4 * max(item[2] for item in pending))))
        lines[:0] = [row + [scale, k, x] for row, scale, _, x in pending]
        header = (f"# generator: gen_critical.py 1.0; date {args.date}; python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
                  f"# O 60 digits; S mp.diff 110 digits; X numpy float64 mirror; k={k} measured per type, >=4x mirror error; bound k eps scale, critical rho k sqrt(eps) scale; scale=abs(o)\n"
                  "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n")
        def fmt(value: object) -> str:
            return value if isinstance(value, str) else f"{float(value):.17g}"
        (OUT / f"critical{suffix}.tsv").write_text(header + "".join("\t".join(map(fmt, row)) + "\n" for row in lines), encoding="utf-8")


if __name__ == "__main__":
    main()
