"""Generate PH/PS references without calling the crate; run with --date YYYY-MM-DD."""

import argparse
import importlib.util
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
from scipy.optimize import brentq

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("gen_fixtures", HERE / "gen_fixtures.py")
assert SPEC is not None
assert SPEC.loader is not None
G = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = G
SPEC.loader.exec_module(G)
F = G.F


def sat_start(fl: dict, p: object, lo: object, hi: object, m: object) -> list | None:
    """Mirror the bounded search for a nontrivial coexistence solution."""
    if p >= m.c(fl["p_crit"]):
        return None
    for i in range(64):
        t = lo + (min(hi, m.c(fl["t_crit"])) - lo) * m.c(i / 64)
        rl, v = m.density(fl, p, t, 0), m.density(fl, p, t, 1)
        if rl is None or v is None or rl - v <= 1024 * m.eps * rl:
            continue
        s = m.saturation_p(fl, p, t, rl, v)
        if s is not None and lo <= s[0] <= hi and s[1]-s[2] > 1024*m.eps*s[1]:
            return s
    return None


def mirror(fl: dict, args: list, j: int, sat: list | None, m: object) -> list:
    """Mirror quality or stable-density bisection in the requested precision."""
    _, p, target, lo, hi = [m.c(a) for a in args]
    if sat is not None:
        t, rl, v = sat
        a, b = m.state(fl, t, rl)[j], m.state(fl, t, v)[j]
        if a <= target <= b:
            q = (target-a)/(b-a)
            return [t, m.one/((m.one-q)/rl+q/v), q]
    a = m.state(fl, lo, m.density(fl, p, lo, 2))[j] - target
    for _ in range(200):
        t = lo + m.half*(hi-lo)
        rho = m.density(fl, p, t, 2)
        g = m.state(fl, t, rho)[j] - target
        if g == 0 or t <= lo or t >= hi:
            return [t, rho]
        if (a > 0) == (g > 0):
            lo, a = t, g
        else:
            hi = t
    return [t, rho]


def pressure_rows(code: int, fl: dict, ratio: str) -> list:
    """Ten single-phase temperatures and three qualities per subcritical pressure."""
    p, lo, hi = [F.f32(x) for x in
                 (mp.mpf(ratio)*fl["p_crit"], .6*fl["t_crit"], 1.4*fl["t_crit"])]
    sats = {name: sat_start(fl, m.c(p), m.c(lo), m.c(hi), m)
            for name, m in G.TYPES.items()}
    sat = sats["f64"]
    exact = F.saturation_p_o(fl, p, mp.mpf(float(sat[0])),
                            tuple(mp.mpf(float(x)) for x in sat[1:]))[0] if sat else None
    states = []
    for i in range(10):
        t = F.f32(fl["t_crit"]*(mp.mpf("0.7")+mp.mpf("0.6")*i/9))
        start = G.TYPES["f64"].density(fl, float(p), float(t), 2)
        rho = mp.findroot(lambda rr, t=t: F.pressure_parts(fl, t, rr)[0]-p, start)
        states.append((t, rho, None))
    if exact:
        states += [(exact[0], None, mp.mpf(q)) for q in ("0.1", "0.5", "0.9")]
    rows = []
    for t, rho, q in states:
        for fn, j in (("flash_ph", 3), ("flash_ps", 4)):
            if q is None:
                target = F.f32(F.state_o(fl, t, rho)[j])
                rt, rr = mp.findroot(lambda tt, rr, j=j, target=target: (
                    F.pressure_parts(fl, tt, rr)[0]-p, F.state_o(fl, tt, rr)[j]-target), (t, rho))
                out = [rt, rr]
                tx = brentq(lambda tt, rr=rr, j=j, target=target:
                            G.X.state(fl, tt, G.X.density(fl, float(p), tt,
                             float(rr)))[j]-float(target), float(rt)*(1-1e-8), float(rt)*(1+1e-8))
                xs = [tx, G.X.density(fl, float(p), tx, float(rr))]
            else:
                tt, rl, v = exact
                a, b = F.state_o(fl, tt, rl)[j], F.state_o(fl, tt, v)[j]
                target = F.f32(a+q*(b-a))
                qq = (target-a)/(b-a)
                out = [tt, 1/((1-qq)/rl+qq/v), qq]
                xt, xl, xv = G.X.saturation_p(fl, float(p), *map(float, exact))
                xa, xb = G.X.state(fl, xt, xl)[j], G.X.state(fl, xt, xv)[j]
                xq = (float(target)-xa)/(xb-xa)
                xs = [xt, 1/((1-xq)/xl+xq/xv), xq]
            args = [code, p, target, lo, hi]
            for k, o in enumerate(out):
                rows.append(G.Row(fn, [*args, k], o=o, scale=abs(o)*2,
                    x=G.x_value(xs[k], o, abs(o)*2), out=k,
                    mirror=lambda m, a=args, j=j, k=k: mirror(
                        fl, a, j, sats["f64" if m.f == np.float64 else "f32"], m)[k]))
    return rows


def main() -> None:
    """Write only the new data files, using the shared bound calculation."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mp.mp.dps = 60
    rows = []
    print("computing fluid critical points", flush=True)
    for code, fl in G.fluids().items():
        for ratio in ("0.2", "0.5", "0.9", "1.5"):
            print("pressure rows", code, ratio, flush=True)
            rows += pressure_rows(code, fl, ratio)
    for fn, name in (("flash_ph", "h"), ("flash_ps", "s")):
        for args, error in (([1, 0, 0, 200, 600, 0], "p"),
                            ([1, 1e6, mp.nan, 200, 600, 0], name),
                            ([1, 1e6, 0, 0, 600, 0], "t_lo"),
                            ([1, 1e6, 0, 600, 200, 0], "t_hi")):
            rows.append(G.err_row(fn, args, "InvalidInput:"+error))
    stats = {}
    folder = HERE.parent.parent / "tests" / "data"
    folder.mkdir(exist_ok=True)
    for name, suffix in (("f64", ""), ("f32", "_f32")):
        body = G.finish(rows, name, stats)
        header = G.header(name, date, stats, len(body))
        header[0] = header[0].replace("gen_fixtures.py", "gen_flash_ph.py")
        header[2] = "# O: 60-digit pressure/property or coexistence findroot; a6: T, rho, q"
        header[4] = header[4].replace("tools/oracle/mirror.py", "tools/oracle/gen_flash_ph.py")
        G.write(folder / f"flash_ph{suffix}.tsv", header + body)


if __name__ == "__main__":
    main()
