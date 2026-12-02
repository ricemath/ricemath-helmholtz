"""Generate saturation-slope fixtures: drho/dT, dh/dT and the saturated heat capacity.

Route O: mpmath 60 digit formulas of the row at the 60 digit saturation solution.
Route S: central differences of the saturated rho, h and s in T at 110 digits.
Route X: scipy fsolve saturation at T +- h and central differences (rho slopes, x column).
"""
from __future__ import annotations

import argparse
import importlib.util
import pathlib
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"
COLUMNS = "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx"
K = 256


def load(name: str) -> ModuleType:
    """Load an oracle module from this directory."""
    if str(HERE) not in sys.path:
        sys.path.insert(0, str(HERE))
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise RuntimeError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
X = load("routex")


def fmt(value: object) -> str:
    """Format one reference value as a round-trippable decimal."""
    return f"{float(value):.17g}"  # type: ignore[arg-type]


def branch(fl: dict, t: mp.mpf, rho: mp.mpf, d: mp.mpf) -> tuple:
    """Return the slopes (drho/dT, dh/dT, c_sat) of one saturated branch."""
    st = F.state_o(fl, t, rho)
    drho = (d - st[11]) / st[10]
    dh = st[7] + st[11] / rho + (st[10] / rho - t * st[11] / (rho * rho)) * drho
    c_sat = st[7] - t * st[11] / (rho * rho) * drho
    return drho, dh, c_sat


def slopes_o(fl: dict, t: mp.mpf, rl: mp.mpf, rv: mp.mpf) -> tuple:
    """Return the six outputs at the saturated densities."""
    liquid, vapor = F.state_o(fl, t, rl), F.state_o(fl, t, rv)
    d = (vapor[3] - liquid[3]) / (t * (1 / rv - 1 / rl))
    bl, bv = branch(fl, t, rl, d), branch(fl, t, rv, d)
    return (bl[0], bv[0], bl[1], bv[1], bl[2], bv[2])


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


def route_x(fl: dict, t: float, rl0: float, rv0: float) -> tuple:
    """Central differences of the scipy fsolve saturation densities."""
    step = 1e-5 * t
    hi = X.saturation_t(fl, t + step, rl0, rv0)
    lo = X.saturation_t(fl, t - step, rl0, rv0)
    return (hi[1] - lo[1]) / (2 * step), (hi[2] - lo[2]) / (2 * step)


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
            x_rho = route_x(fl, float(t), float(rl0), float(rv0))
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
