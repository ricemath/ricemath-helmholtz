"""Generate quality flashes from independent O/S/X routes; never call the crate."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from mirror import Mirror

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
G = __import__("gen_fixtures")
F = G.F
mp = G.mp


def mixture(sat: tuple, weights: tuple, liquid: list, vapor: list) -> list:
    """Combine phase molar properties and reciprocal density."""
    t, p, rl, rv = sat
    q, one = weights
    return [t, p, rl, rv, one / ((one-q)/rl+q/rv),
            *(liquid[j]+q*(vapor[j]-liquid[j]) for j in (2, 3, 4))]


def mirror(fl: dict, fn: str, args: list, m: Mirror) -> list | None:
    """Evaluate the stated method with numpy operations in the target type."""
    _, a, q, t0, rl0, rv0 = [m.c(v) for v in args]
    sat = m.saturation_t(fl, a, rl0, rv0) if fn == "flash_tq" else m.saturation_p(
        fl, a, t0, rl0, rv0)
    if sat is None:
        return None
    t, p = (a, sat[0]) if fn == "flash_tq" else (sat[0], a)
    rl, rv = sat[1:]
    liquid, vapor = m.state(fl, t, rl), m.state(fl, t, rv)
    if liquid is None or vapor is None:
        return None
    return mixture((t, p, rl, rv), (q, m.one), liquid, vapor)


def reference(fl: dict, fn: str, args: list, sat: tuple) -> tuple:
    """Solve coexistence at 60 digits and check diff-based states at 110 digits."""
    _, a, q, t0, rl0, rv0 = args
    if fn == "flash_tq":
        p, rl, rv = sat
        t = a
    else:
        (t, rl, rv), _ = F.saturation_p_o(fl, a, t0, (rl0, rv0))
        p = a
    liquid, vapor = F.state_o(fl, t, rl), F.state_o(fl, t, rv)
    out = mixture((t, p, rl, rv), (q, mp.mpf(1)), liquid, vapor)
    res = F.saturation_s_residual(fl, t, rl, rv)
    G.s_check("coexistence", max(abs(v) for v in res), mp.mpf(0), mp.mpf(1))
    check = mixture((t, p, rl, rv), (q, mp.mpf(1)), F.state_s(fl, t, rl), F.state_s(fl, t, rv))
    xt, xp = float(t), float(p)
    if fn == "flash_tq":
        xp, xl, xv = G.X.saturation_t(fl, xt, float(rl)*(1+1e-7), float(rv)*(1-1e-7))
    else:
        xt, xl, xv = G.X.saturation_p(fl, xp, xt, float(rl)*(1+1e-7), float(rv)*(1-1e-7))
    xs = mixture((xt, xp, xl, xv), (float(q), 1.0), G.X.state(fl, xt, xl),
                 G.X.state(fl, xt, xv))
    for o, s in zip(out, check, strict=True):
        G.s_check("quality state", o, s, max(1, abs(o)))
    return out, xs


def value_rows(code: int, fl: dict, ratio: str) -> list:
    """Generate both flashes, every output and five qualities at one temperature."""
    t = F.f32(fl["t_crit"]*mp.mpf(ratio))
    sat, _ = F.saturation_o(fl, t)
    p, rl, rv = sat
    rl0, rv0 = F.f32(rl+(rl-rv)/20), F.f32(rv*(1-(rl-rv)/rl/10))
    rows = []
    for fn in ("flash_tq", "flash_pq"):
        for quality in ("0", "0.25", "0.5", "0.9", "1"):
            args = [code, t if fn == "flash_tq" else F.f32(p), F.f32(quality), t, rl0, rv0]
            out, xs = reference(fl, fn, args, sat)
            mirrors = {name: mirror(fl, fn, args, m) for name, m in G.TYPES.items()}
            for j, o in enumerate(out):
                scale = max(1, 2*abs(o))
                rows.append(G.Row(fn, [*args, j], o=o, scale=scale,
                    x=G.x_value(xs[j], o, scale), out=j,
                    mirror=lambda m, j=j, values=mirrors: (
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
            for ratio in ("0.55", "0.65", "0.75", "0.85", "0.95", "0.98"):
                rows += value_rows(code, fl, ratio)
            for fn, field in (("flash_tq", "t"), ("flash_pq", "p")):
                a = F.f32(fl["t_crit"]*.8 if fn == "flash_tq" else fl["p_crit"]*.5)
                args = [code, a, mp.mpf(0), F.f32(fl["t_crit"]*.8),
                        F.f32(fl["rho_crit"]*2), F.f32(fl["rho_crit"]*.1), 0]
                for q in (mp.mpf("-0.1"), mp.mpf("1.5"), mp.nan):
                    rows.append(G.err_row(fn, [*args[:2], q, *args[3:]], "InvalidInput:quality"))
                for bad in (0, mp.nan, fl["t_crit" if fn == "flash_tq" else "p_crit"],
                            2*fl["t_crit" if fn == "flash_tq" else "p_crit"]):
                    rows.append(G.err_row(fn, [code, bad, *args[2:]], "InvalidInput:"+field))
        stats = {}
        for name, suffix in (("f64", ""), ("f32", "_f32")):
            body = G.finish(rows, name, stats)
            header = G.header(name, date, stats, len(body))
            header[0] = header[0].replace("gen_fixtures.py", "gen_flash_quality.py")
            header[4] = header[4].replace("mirror.py", "gen_flash_quality.py")
            G.write(HERE.parent.parent / "tests" / "data" / f"flash_quality{suffix}.tsv",
                    header+body)
