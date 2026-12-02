"""Generate saturation-slope fixtures: drho/dT, dh/dT and the saturated heat capacity.

Route O: mpmath 60 digit formulas of the row at the 60 digit saturation solution.
Route S: central differences of the saturated rho, h and s in T at 110 digits.
Route X: scipy fsolve saturation at T +- h and central differences (rho slopes, x column).
"""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np  # pyright: ignore[reportMissingImports]
import scipy  # pyright: ignore[reportMissingImports]

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"
COLUMNS = "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx"
K = 256


sys.path.insert(0, str(HERE))
load = importlib.import_module("gen_state_derived").load  # reuse the shared oracle loader

F = load("formulas")
X = load("routex")


def fmt(value: object) -> str:
    """Format one reference value as a round-trippable decimal."""
    return f"{float(value):.17g}"  # type: ignore[arg-type]


def slopes_o(fl: dict, t: mp.mpf, rl: mp.mpf, rv: mp.mpf) -> tuple:
    """Return the six outputs (drho/dT, dh/dT, c_sat; liquid then vapor) at the saturated densities."""
    sts = [F.state_o(fl, t, rho) for rho in (rl, rv)]
    d = (sts[1][3] - sts[0][3]) / (t * (1 / rv - 1 / rl))
    out = [[], [], []]
    for st, rho in zip(sts, (rl, rv), strict=True):
        drho = (d - st[11]) / st[10]
        out[0].append(drho)
        out[1].append(st[7] + st[11] / rho + (st[10] / rho - t * st[11] / (rho * rho)) * drho)
        out[2].append(st[7] - t * st[11] / (rho * rho) * drho)
    return (out[0][0], out[0][1], out[1][0], out[1][1], out[2][0], out[2][1])


def route_s(fl: dict, t: mp.mpf, props: tuple) -> None:
    """Check the rho, h and s slopes against central differences in T at 110 digits."""
    with mp.workdps(110):
        step = mp.mpf("1e-10") * t

        def at(temp: mp.mpf) -> tuple:
            (_, rl, rv), _ = F.saturation_o(fl, temp)
            liquid, vapor = F.state_o(fl, temp, rl), F.state_o(fl, temp, rv)
            return rl, rv, liquid[3], vapor[3], liquid[4], vapor[4]

        hi, lo = at(t + step), at(t - step)
        diff = [(a - b) / (2 * step) for a, b in zip(hi, lo, strict=True)]
        expected = (diff[0], diff[1], diff[2], diff[3], t * diff[4], t * diff[5])
        for got, want in zip(props, expected, strict=True):
            if abs(got - want) > mp.mpf("1e-8") * max(1, abs(want)):
                message = f"route S mismatch: formula {got} diff {want}"
                raise RuntimeError(message)


def main() -> None:
    """Generate f64 and f32 saturation-slope fixture tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# generator: tools/oracle/gen_saturation_slopes.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}\n"
        "# bound: |y - o| <= k eps scale; scale=|o| plus the change of o under the solver "
        "density noise; k=256; route O mpmath 60 digits; route S central differences in T; "
        "route X scipy fsolve central differences (x column, rho slopes)\n" + COLUMNS + "\n"
    )
    lines = [header]
    for code in (1, 2):
        fl = F.fluid(code)
        crit = F.critical_point(fl)
        fl = F.fluid(code, {key: F.f32(value) for key, value in crit.items()})
        for ratio in ("0.5", "0.6", "0.7", "0.8", "0.9", "0.95", "0.99", "0.995"):
            t = F.f32(fl["t_crit"] * mp.mpf(ratio))
            with mp.workdps(60):
                vals, noise = F.saturation_o(fl, t)
                rl, rv = vals[1], vals[2]
                rl0, rv0 = F.f32(rl + (rl - rv) / 20), F.f32(rv * (1 - (rl - rv) / rl / 10))
                props = slopes_o(fl, t, rl, rv)
                tiny = mp.mpf("1e-9")
                moved = slopes_o(fl, t, rl + tiny * noise[1], rv + tiny * noise[2])
                scales = tuple(
                    max(1.0, abs(x) + abs(y - x) / tiny) for x, y in zip(props, moved, strict=True)
                )
            route_s(fl, t, props)
            step = 1e-5 * float(t)
            hi = X.saturation_t(fl, float(t) + step, float(rl0), float(rv0))
            lo = X.saturation_t(fl, float(t) - step, float(rl0), float(rv0))
            x_rho = ((hi[1] - lo[1]) / (2 * step), (hi[2] - lo[2]) / (2 * step))
            for out, (value, scale) in enumerate(zip(props, scales, strict=True)):
                x = fmt(x_rho[out]) if out < 2 else "-"
                prefix = (
                    f"saturation_slopes\t{code}\t{ratio}\t{fmt(t)}\t{fmt(rl0)}\t{fmt(rv0)}\t{out}"
                )
                lines.append(f"{prefix}\t-\t{fmt(value)}\t{fmt(scale)}\t{K}\t{x}\n")
        for bad in ("0", "-1"):
            t_bad = mp.mpf(bad) * fl["t_crit"]
            prefix = f"saturation_slopes\t{code}\t{bad}\t{fmt(t_bad)}\t{fmt(rl0)}\t{fmt(rv0)}\t0"
            lines.append(f"{prefix}\tInvalidInput:t\t-\t-\t-\t-\n")
    for name in ("saturation_slopes.tsv", "saturation_slopes_f32.tsv"):
        (OUT / name).write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
