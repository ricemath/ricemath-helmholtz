"""Generate derived-state fixtures from the independent Helmholtz oracle routes."""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np  # pyright: ignore[reportMissingImports]
import scipy  # pyright: ignore[reportMissingImports]

if TYPE_CHECKING:
    from types import ModuleType

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"


def load(name: str) -> ModuleType:
    """Load an oracle module from the sibling tools directory."""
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
M = load("mirror")
X = load("routex")
NAMES = ["kappa_t", "alpha_p", "mu_jt", "kappa_s", "gamma", "kappa_isentropic"]
COLUMNS = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup"


def derived(vals: list, t: mp.mpf, rho: mp.mpf, mass: mp.mpf) -> list:
    """Compute six derived properties from dimensional state values."""
    p, _, _, _, _, _, _, cv, cp, w, dp_rho, dp_t, _ = vals
    kt = 1 / (rho * dp_rho)
    ap = dp_t / (rho * dp_rho)
    return [
        kt,
        ap,
        (t * ap - 1) / (rho * cp),
        1 / (rho * mass * w * w),
        cp / cv,
        rho * mass * w * w / p,
    ]


def route_s(fl: dict, t: mp.mpf, rho: mp.mpf) -> list:
    """Compute independent properties from numerical Helmholtz derivatives."""
    with mp.workdps(F.DPS_S):
        def a(tt: mp.mpf, rr: mp.mpf) -> mp.mpf:
            return F.helmholtz_value(fl, tt, rr)
        mp.diff(a, (t, rho), (1, 0))
        ar = mp.diff(a, (t, rho), (0, 1))
        att = mp.diff(a, (t, rho), (2, 0))
        atr = mp.diff(a, (t, rho), (1, 1))
        arr = mp.diff(a, (t, rho), (0, 2))
        p = rho * rho * ar
        dp_rho = 2 * rho * ar + rho * rho * arr
        dp_t = rho * rho * atr
        cv = -t * att
        cp = cv + t * dp_t**2 / (rho * rho * dp_rho)
        w = mp.sqrt((dp_rho + t * dp_t**2 / (rho * rho * cv)) / fl["molar_mass"])
        st = [p, 0, 0, 0, 0, 0, 0, cv, cp, w, dp_rho, dp_t, 0]
        return derived(st, t, rho, fl["molar_mass"])


def state_scale(fl: dict, t: mp.mpf, rho: mp.mpf, j: int, o: mp.mpf) -> mp.mpf:
    """Propagate route O state scales into each derived property."""
    # The state formulas' component scales are evaluated from route O, then propagated
    # through each derived-property expression using the sum of absolute terms.
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    i, _ = F.alpha0_o(fl["ideal"], dl, tau)
    r = F.alphar_o(fl, dl, tau)[0]
    rt = fl["r"] * t
    x1, x2, x3 = dl*r[1], dl*dl*r[3], dl*tau*r[4]
    dpr, y = 1+2*x1+x2, 1+x1-x3
    ctt = tau*tau*(i[5]+r[5])
    cv = -fl["r"]*ctt
    cp = cv+fl["r"]*(y*y/dpr)
    p, dp_rho, dp_t = rho*rt*(1+x1), rt*dpr, rho*fl["r"]*y
    w2 = rt/fl["molar_mass"]*(dpr-y*y/ctt)
    vals = [p, 0, 0, 0, 0, 0, 0, cv, cp, mp.sqrt(w2), dp_rho, dp_t, 0]
    raw = [1/(rho*dp_rho), dp_t/(rho*dp_rho), (t*dp_t/(rho*dp_rho)-1)/(rho*cp),
           1/(rho*fl["molar_mass"]*w2), cp/cv, rho*fl["molar_mass"]*w2/p]
    # Conservative magnitudes of constituent terms; preserve a nonzero scale.
    scales = [abs(raw[0])+abs(1/(rho*dp_rho)), abs(raw[1])+abs(dp_t/(rho*dp_rho)),
              abs(raw[2])+abs(t*dp_t/(rho*dp_rho))+1, abs(raw[3])+abs(raw[3]),
              abs(raw[4])+abs(cp/cv), abs(raw[5])+abs(raw[5])]
    _ = vals, o
    return max(scales[j], mp.mpf("1e-300"))


def rows(date: str, typename: str) -> list[str]:
    """Build output rows for one floating-point type."""
    typ = np.float64 if typename == "f64" else np.float32
    eps = float(np.finfo(typ).eps)
    mirrors = {}
    records = []
    points = []
    for code in F.FLUID:
        fl = F.fluid(code)
        cp = F.critical_point(fl)
        fl = F.fluid(code, {k: F.f32(v) for k, v in cp.items()})
        mirrors[code] = M.Mirror(typ)
        for tr in ["0.5", "0.8", "0.98", "1.02", "1.5", "3.0"]:
            for dr in ["1e-4", "0.02", "0.3", "1.0", "1.5", "2.0", "2.5"]:
                t, rho = F.f32(fl["t_crit"]*mp.mpf(tr)), F.f32(fl["rho_crit"]*mp.mpf(dr))
                points.append((code, fl, t, rho))
    for code, fl, t, rho in points:
        vals = F.state_o(fl, t, rho)
        if vals == "NoValue":
            continue
        os = derived(vals,t,rho,fl["molar_mass"])
        ss = route_s(fl,t,rho)
        for j,(o,s) in enumerate(zip(os,ss,strict=True)):
            scale=state_scale(fl,t,rho,j,o)
            if abs(o-s)>mp.mpf("1e-30")*scale:
                message = f"route S mismatch {code} {t} {rho} {j}"
                raise RuntimeError(message)
            xs=X.state(fl,float(t),float(rho))
            x = (
                None
                if not all(math.isfinite(v) for v in xs)
                else derived(xs, float(t), float(rho), float(fl["molar_mass"]))[j]
            )
            mir=mirrors[code].state(fl,mirrors[code].c(t),mirrors[code].c(rho))
            mval = (
                None
                if mir is None
                else derived(
                    mir,
                    mirrors[code].c(t),
                    mirrors[code].c(rho),
                    mirrors[code].c(fl["molar_mass"]),
                )[j]
            )
            records.append(([code,t,rho,j],None,o,scale,x,(mval-o)/(eps*scale)))
    records.extend(
        [
            ([1, mp.mpf(0), mp.mpf(1), 0], "InvalidInput:t", None, None, None, 0),
            ([1, mp.mpf(1), mp.mpf(0), 0], "InvalidInput:rho", None, None, None, 0),
            (
                [1, mp.mpf("0.8") * F.fluid(1)["t_red"], F.fluid(1)["rho_red"], 0],
                "NoValue",
                None,
                None,
                None,
                0,
            ),
        ]
    )
    ks = {
        j: max(
            16,
            2
            ** math.ceil(
                math.log2(
                    max(
                        1,
                        4
                        * max(
                            abs(float(record[5]))
                            for record in records
                            if record[1] is None and record[0][3] == j
                        ),
                    )
                )
            ),
        )
        for j in range(6)
    }
    lines=[]
    for args,err,o,scale,x,_ in records:
        fields=[str(v) for v in args]+["-"]*3
        if err:
            lines.append(
                "\t".join(
                    ["state_derived", *fields, err, "-", "-", "-", "-", "-", "-"]
                )
            )
        else:
            j = int(args[3])
            x_text = (
                "-"
                if x is None or abs(x - float(o)) > 1e-9 * float(scale)
                else repr(float(x))
            )
            values = [
                "state_derived",
                *fields[:7],
                "-",
                mp.nstr(o, 30),
                mp.nstr(scale, 30),
                str(ks[j]),
                x_text,
                "-",
                "-",
            ]
            lines.append("\t".join(values))
    header = (
        f"# generator: tools/oracle/gen_state_derived.py 1.0; date {date}; "
        f"python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}"
    )
    return [
        header,
        (
            f"# type: {typename}; routes O formulas at 60 digits, "
            "S mpmath.diff at 110 digits, X numpy float64; bound k eps scale"
        ),
        (
            "# route P: dilute limits and kappa_t/kappa_s = gamma are checked in "
            "tests/state_derived.rs"
        ),
        COLUMNS,
        *lines,
    ]


def main() -> int:
    """Generate the f64 and f32 derived-state fixtures."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = F.DPS_O
    OUT.mkdir(parents=True, exist_ok=True)
    for kind, name in [("f64", "state_derived.tsv"), ("f32", "state_derived_f32.tsv")]:
        (OUT / name).write_text("\n".join(rows(date, kind)) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
