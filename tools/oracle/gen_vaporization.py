"""Generate vaporization fixtures: enthalpy, entropy and Clapeyron slope at saturation.

Route O: mpmath findroot of equal pressure and Gibbs energy at 60 digits, then the formulas.
Route S: mpmath.diff of the route O saturation pressure at 110 digits, for dp_dt.
Route X: scipy fsolve saturation roots (routex.py); the x column is the float64 route X value.
"""
from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"
COLUMNS = "function\tfluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx"


def load(name: str):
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
K = 256


def fmt(value: object) -> str:
    return f"{float(value):.17g}"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# generator: tools/oracle/gen_vaporization.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}\n"
        "# bound: |y - o| <= k eps scale; scale=|o| plus propagated solver density noise; k=256; "
        "route O mpmath findroot; route S mpmath.diff; route X scipy fsolve (rho columns)\n"
        + COLUMNS
        + "\n"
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
                _, nl, nv = noise
                rl0, rv0 = F.f32(rl + (rl - rv) / 20), F.f32(rv * (1 - (rl - rv) / rl / 10))
                l = F.state_o(fl, t, rl)
                v = F.state_o(fl, t, rv)
                dh, ds = v[3] - l[3], v[4] - l[4]
                dp = dh / (t * (1 / rv - 1 / rl))
                props = (dh, ds, dp)
                # Propagate the saturation solver's density noise through each property.
                # The ideal density terms cancel in dh and ds; derivatives are evaluated
                # independently from the route O Helmholtz formulas.
                h_l = mp.diff(lambda rho: F.state_o(fl, t, rho)[3], rl)
                h_v = mp.diff(lambda rho: F.state_o(fl, t, rho)[3], rv)
                s_l = mp.diff(lambda rho: F.state_o(fl, t, rho)[4], rl)
                s_v = mp.diff(lambda rho: F.state_o(fl, t, rho)[4], rv)
                dh_noise = abs(h_l) * nl + abs(h_v) * nv
                ds_noise = abs(s_l) * nl + abs(s_v) * nv
                volume = t * (1 / rv - 1 / rl)
                volume_noise = t * (nv / (rv * rv) + nl / (rl * rl))
                dp_noise = dh_noise / abs(volume) + abs(dh) * volume_noise / (volume * volume)
                scales = tuple(max(1.0, abs(x) + n) for x, n in zip(props, (dh_noise, ds_noise, dp_noise)))
            with mp.workdps(110):
                # Central difference of the saturation pressure (mp.diff returned 0 here).
                step = mp.mpf("1e-8") * t
                slope = (
                    F.saturation_o(fl, t + step)[0][0] - F.saturation_o(fl, t - step)[0][0]
                ) / (2 * step)
                if abs(slope - dp) > mp.mpf("1e-12") * max(1, abs(dp)):
                    raise RuntimeError(f"route S dp_dt mismatch: diff {slope} clapeyron {dp}")
            for out, (value, scale) in enumerate(zip(props, scales)):
                prefix = f"vaporization\t{code}\t{ratio}\t{fmt(t)}\t{fmt(rl0)}\t{fmt(rv0)}\t{out}"
                lines.append(f"{prefix}\t-\t{fmt(value)}\t{fmt(scale)}\t{K}\t-\n")
        # Error rows: a non-positive temperature is an invalid input.
        for bad in ("0", "-1"):
            t_bad = mp.mpf(bad) * fl["t_crit"]
            prefix = f"vaporization\t{code}\t{bad}\t{fmt(t_bad)}\t{fmt(rl0)}\t{fmt(rv0)}\t0"
            lines.append(f"{prefix}\tInvalidInput:t\t-\t-\t-\t-\n")
    for name in ("vaporization.tsv", "vaporization_f32.tsv"):
        (OUT / name).write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
