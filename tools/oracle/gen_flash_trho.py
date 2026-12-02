"""Generate density flashes with independent O/S/X routes and numpy tolerances."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from formulas import mp as numeric
    from mirror import Mirror

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
Q = __import__("gen_flash_quality")
G, F, mp = Q.G, Q.F, Q.mp


def outputs(t: numeric.mpf | float, rho: numeric.mpf | float, sat: tuple | None,
            states: tuple, one: numeric.mpf | float) -> list:
    """Classify and combine properties; states use the O/S/X property ordering."""
    if sat is None or rho >= sat[1] or rho <= sat[2]:
        st = states[0]
        return [one-one, one-one, st[0], *st[2:5]]
    p, rl, rv = sat
    q = (one/rho-one/rl)/(one/rv-one/rl)
    mix = Q.mixture((t, p, rl, rv), (q, one), *states[1:])
    return [one, q, p, *mix[5:]]


def references(fl: dict, args: list, sat: tuple | None) -> tuple:
    """Check analytic O against diff-based S, and solve saturation independently for X."""
    _, t, rho, _, _ = args
    split = sat is not None and sat[2] < rho < sat[1]
    densities = (rho, sat[1], sat[2]) if sat is not None and split else (rho,)
    # The homogeneous interior may be unstable; only its unused placeholder is needed.
    os = tuple(F.state_o(fl, t, r) if i or not split else None
               for i, r in enumerate(densities))
    ss = tuple(F.state_s(fl, t, r) if i or not split else None
               for i, r in enumerate(densities))
    out = outputs(t, rho, sat, os, mp.mpf(1))
    check = outputs(t, rho, sat, ss, mp.mpf(1))
    for o, s in zip(out, check, strict=True):
        G.s_check("density flash", o, s, max(1, abs(o)))
    xsat = None
    if sat is not None:
        G.s_check("coexistence", max(abs(v) for v in
                  F.saturation_s_residual(fl, t, *sat[1:])), mp.mpf(0), mp.mpf(1))
        xsat = G.X.saturation_t(fl, float(t), float(sat[1])*(1+1e-7),
                                float(sat[2])*(1-1e-7))
    xsplit = xsat is not None and xsat[2] < float(rho) < xsat[1]
    xd = (float(rho), *xsat[1:]) if xsat is not None and xsplit else (float(rho),)
    states = tuple(G.X.state(fl, float(t), r) if i or not xsplit else None
                   for i, r in enumerate(xd))
    return out, outputs(float(t), float(rho), xsat, states, 1.0)


def mirror(fl: dict, args: list, m: Mirror) -> list | None:
    """Mirror the two saturation calls and lever rule in the target precision."""
    _, t, rho, rl0, rv0 = [m.c(v) for v in args]
    sat = None if t >= m.c(fl["t_crit"]) else m.saturation_t(fl, t, rl0, rv0)
    if t < m.c(fl["t_crit"]) and sat is None:
        return None
    if sat is None or rho >= sat[1] or rho <= sat[2]:
        st = m.state(fl, t, rho)
        return None if st is None else [m.f(0), m.f(0), st[0], *st[2:5]]
    q = (m.one/rho-m.one/sat[1])/(m.one/sat[2]-m.one/sat[1])
    mix = Q.mirror(fl, "flash_tq", [args[0], t, q, t, *sat[1:]], m)
    return None if mix is None else [m.one, q, mix[1], *mix[5:]]


def rows_for(code: int, fl: dict, ratio: str) -> list:
    """Cover both sides, rounded endpoints, two interior densities, and supercriticality."""
    t = F.f32(fl["t_crit"]*mp.mpf(ratio))
    sat, noise = F.saturation_o(fl, t) if t < fl["t_crit"] else (None, None)
    rl, rv = sat[1:] if sat else (fl["rho_crit"]*2, fl["rho_crit"]/10)
    densities = (rl*mp.mpf("1.01"), rl, 1/((1/rl+1/rv)/2),
                 1/(mp.mpf("0.2")/rl+mp.mpf("0.8")/rv), rv, rv*mp.mpf("0.99"))
    rows = []
    for rho in densities if sat else (rv,):
        args = [code, t, F.f32(rho), F.f32(rl+(rl-rv)/20), F.f32(rv*mp.mpf("0.95"))]
        out, xs = references(fl, args, sat)
        mirrors = {name: mirror(fl, args, m) for name, m in G.TYPES.items()}
        # Rounded endpoints can cross the computed f32 boundary; omit that ambiguous case.
        for name, values in mirrors.items():
            if values is not None and values[0] != out[0]:
                mirrors[name] = None
        scales = [max(1, 2*abs(o)) for o in out]
        if sat is not None and out[0] == 1:
            assert noise is not None
            p, liquid, vapor = sat
            def shifted(rl: numeric.mpf, rv: numeric.mpf,
                        rho: numeric.mpf = args[2], p: numeric.mpf = p) -> list:
                return outputs(t, rho, (p, rl, rv),
                               (None, F.state_o(fl, t, rl), F.state_o(fl, t, rv)), mp.mpf(1))
            # Propagate coexistence evaluation noise through the inverse-density lever rule.
            for j in (1, 3, 4, 5):
                dl = mp.diff(lambda r, j=j, v=vapor, fn=shifted: fn(r, v)[j], liquid)
                dv = mp.diff(lambda r, j=j, liq=liquid, fn=shifted: fn(liq, r)[j], vapor)
                scales[j] += abs(dl)*noise[1]+abs(dv)*noise[2]
            scales[2] += noise[0]
        for j, o in enumerate(out):
            scale = scales[j]
            rows.append(G.Row("flash_trho", [*args, j], o=o, scale=scale, out=j,
                x=G.x_value(xs[j], o, scale), mirror=lambda m, j=j, values=mirrors: (
                    None if (v := values["f64" if m is G.TYPES["f64"] else "f32"])
                    is None else v[j])))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        rows = []
        for code, fl in G.fluids().items():
            for ratio in ("0.7", "0.99", "1.1"):
                rows.extend(rows_for(code, fl, ratio))
            args = [code, F.f32(fl["t_crit"]), 1, 2, 1, 0]
            for i, name in enumerate(("t", "rho", "rho_l0", "rho_v0"), start=1):
                for bad in (0, -1, mp.nan, mp.inf, -mp.inf):
                    a = args.copy()
                    a[i] = bad
                    rows.append(G.err_row("flash_trho", a, "InvalidInput:"+name))
            rows.append(G.err_row("flash_trho", [*args[:4], 2, 0], "InvalidInput:rho_v0"))
        stats = {}
        for name, suffix in (("f64", ""), ("f32", "_f32")):
            body = G.finish(rows, name, stats)
            header = G.header(name, date, stats, len(body))
            header[0] = header[0].replace("gen_fixtures.py", "gen_flash_trho.py")
            header[4] = header[4].replace("mirror.py", "gen_flash_trho.py")
            header.insert(1, "# Rounded endpoint cases with a mirror phase mismatch are dropped.")
            G.write(HERE.parent.parent / "tests" / "data" / f"flash_trho{suffix}.tsv", header+body)
