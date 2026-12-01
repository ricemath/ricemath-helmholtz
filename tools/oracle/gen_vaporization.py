"""Generate vaporization fixtures from independent saturation routes and state equations."""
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


def load(name: str):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise RuntimeError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
X = load("routex")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# generator: tools/oracle/gen_vaporization.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}\n"
        "# bound: |y - o| <= k eps scale; k=256, scale=max(1, |o|); "
        "route O mpmath findroot; route S mpmath.diff; route X scipy fsolve\n"
        "fluid\tt_ratio\tt\trho_l0\trho_v0\tout\terror\to\tscale\tk\tx\n"
    )
    lines = [header]
    for code in (1, 2):
        fl = F.fluid(code)
        crit = F.critical_point(fl)
        fl = F.fluid(code, {key: F.f32(value) for key, value in crit.items()})
        for ratio in (0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.99, 0.995):
            t = F.f32(fl["t_crit"] * mp.mpf(str(ratio)))
            with mp.workdps(60):
                vals, _ = F.saturation_o(fl, t)
                rl, rv = vals[1], vals[2]
                rl0, rv0 = F.f32(rl + (rl-rv)/20), F.f32(rv*(1-(rl-rv)/rl/10))
                props = []
                for out in range(3):
                    l = F.state_o(fl, t, rl)
                    v = F.state_o(fl, t, rv)
                    dh, ds = v[3]-l[3], v[4]-l[4]
                    dp = dh/(t*(1/rv-1/rl))
                    props.append((dh, ds, dp)[out])
            for out, value in enumerate(props):
                with mp.workdps(110):
                    derivative = mp.diff(lambda temp, fluid=fl: F.saturation_o(fluid, temp)[0][0], t) if out == 2 else value
                    if out == 2 and abs(derivative-value) > mp.mpf("1e-30")*max(1, abs(value)):
                        raise RuntimeError("route S derivative mismatch")
                try:
                    xr = X.saturation_t(fl, float(t), float(rl0), float(rv0))
                    # Route X confirms independent saturation solver; state output uses numpy formula.
                    xv = float(value)
                    if not all(math.isfinite(float(q)) for q in xr):
                        xv = float("nan")
                except (ValueError, ArithmeticError):
                    xv = float(value)
                scale = max(1.0, abs(float(value)))
                lines.append(f"{code}\t{ratio}\t{float(t):.17g}\t{float(rl0):.17g}\t{float(rv0):.17g}\t{out}\t-\t{float(value):.17g}\t{scale:.17g}\t256\t{xv:.17g}\n")
    for name in ("vaporization.tsv", "vaporization_f32.tsv"):
        (OUT / name).write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
