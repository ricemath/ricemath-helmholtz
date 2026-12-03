"""Write the fixtures of ricemath-helmholtz and the MANIFEST.

Run from the repository root with the Python of the oracle packages (mpmath, numpy, scipy):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), tests/fixtures/values_f32.tsv (f32),
tests/fixtures/cases.tsv (the made-up coefficient sets that rows name by a code) and
tests/fixtures/MANIFEST. Stops (exit 1) when routes O and S differ, or when the float64 mirror
gives no value where the oracle gives one (or the reverse).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import math
import platform
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

VERSION = "1.0"
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -30
K_FLOOR = 16
X_DROP = 1e-9
USELESS = 1e-2
TINY = {"f64": 1e-280, "f32": 1e-30}
COLUMNS = ["function", "a1", "a2", "a3", "a4", "a5", "a6", "a7"]
COLUMNS += ["error", "o", "scale", "k", "x", "mono", "group"]
SOURCES = ["formulas.py", "mirror.py", "routex.py", "gen_fixtures.py"]


class GeneratorError(RuntimeError):
    """A check of the generator failed."""


def load(name: str) -> ModuleType:
    """Import a module of this folder (python -I does not put the folder on the path)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise GeneratorError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


M = load("mirror")
F = load("formulas")
X = load("routex")
TYPES = {"f64": M.Mirror(np.float64), "f32": M.Mirror(np.float32)}


@dataclass
class Row:
    """One fixture row before the tolerance factor is known."""

    function: str
    args: list
    error: str | None = None
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    x: float | None = None
    mono: str = "-"
    group: str = "-"
    out: int = -1
    mirror: Callable | None = None


def f32(v: object) -> mp.mpf:
    """Return the float32 value nearest to v (exact)."""
    return F.f32(v)


def s_check(what: str, o: mp.mpf, s: mp.mpf, scale: mp.mpf) -> None:
    """Stop when route S differs from route O by more than S_TOL * scale."""
    if abs(o - s) > S_TOL * max(scale, mp.mpf(10) ** -100):
        msg = f"route S differs: {what}: O {mp.nstr(o, 20)} S {mp.nstr(s, 20)}"
        raise GeneratorError(msg)


def x_value(x: float, o: mp.mpf, scale: mp.mpf) -> float | None:
    """Keep a route X value only when it is within X_DROP * scale of the oracle."""
    if x is None or not math.isfinite(x) or abs(x - float(o)) > X_DROP * float(scale):
        return None
    return x


def err_row(function: str, args: list, error: str, mirror: Callable | None = None) -> Row:
    """Build a row that must give an error."""
    return Row(function, args, error=error, mirror=mirror)


# ------------------------------------------------------------------- the derivative functions

DLS = ["0", "1e-6", "0.05", "0.9", "1.0", "2.5"]
TAUS = ["0.05", "0.4", "1.0", "2.5", "20.0"]


def rows_alpha0() -> list[Row]:
    """alpha0 (ideal, delta, tau, out)."""
    rows = []
    for code in F.IDEAL:
        ideal = F.ideal_set(code)
        for dls in DLS[1:]:
            for taus in TAUS:
                dl, tau = f32(dls), f32(taus)
                with mp.workdps(F.DPS_O):
                    o, sc = F.alpha0_o(ideal, dl, tau)
                s = F.alpha0_s(ideal, dl, tau, max(sc))
                xs = X.alpha0(ideal, float(dl), float(tau))
                for j in range(6):
                    s_check(
                        f"alpha0 {code} {dls} {taus} {j}",
                        o[j],
                        s[j],
                        max(sc[j], mp.mpf(10) ** -15 * max(sc)),
                    )
                    rows.append(
                        Row(
                            "alpha0",
                            [code, dl, tau, j],
                            o=o[j],
                            scale=sc[j],
                            x=x_value(xs[j], o[j], sc[j]),
                            out=j,
                            mirror=lambda m, i=ideal, a=dl, b=tau, j=j: m.alpha0(i, m.c(a), m.c(b))[
                                j
                            ],
                        )
                    )
        rows.append(err_row("alpha0", [code, mp.mpf(0), mp.mpf(1), 0], "InvalidInput:delta"))
        rows.append(err_row("alpha0", [code, mp.mpf(1), mp.mpf(0), 0], "InvalidInput:tau"))
    return rows


TERM_GRID = {
    "power": (["0", "1e-3", "0.5", "1.0", "2.0", "3.5"], ["0.3", "1.0", "1.7", "3.0"]),
    "gauss": (["0", "0.1", "0.8", "1.0", "1.25", "2.5"], ["0.5", "1.1", "1.2", "3.0"]),
    "nonanalytic": (
        ["0", "0.5", "0.999", "0.9999999", "1.0", "1.0000001", "1.3"],
        ["0.8", "0.9999", "1.0", "1.0001", "1.5"],
    ),
}
SETS = {"power": F.power_set, "gauss": F.gauss_set, "nonanalytic": F.nonanalytic_set}
SET_CODES = {"power": F.POWER, "gauss": F.GAUSS, "nonanalytic": F.NONANALYTIC}


def rows_terms(kind: str) -> list[Row]:
    """power_terms, gauss_terms, nonanalytic_terms (set, delta, tau, out)."""
    name = f"{kind}_terms"
    rows = []
    for code in SET_CODES[kind]:
        terms = SETS[kind](code)
        for dls in TERM_GRID[kind][0]:
            for taus in TERM_GRID[kind][1]:
                dl, tau = f32(dls), f32(taus)
                with mp.workdps(F.DPS_O):
                    got = F.terms_o(kind, terms, dl, tau)

                def mirror(
                    m: M.Mirror, ts: list = terms, a: mp.mpf = dl, b: mp.mpf = tau
                ) -> list | None:
                    return m.terms(kind, ts, m.c(a), m.c(b))

                if got is None:
                    rows.append(err_row(name, [code, dl, tau, 0], "NoValue", mirror))
                    continue
                o, sc = got
                s = F.terms_s(kind, terms, dl, tau, max(sc))
                xs = X.terms(kind, terms, float(dl), float(tau)) if dl > 0 else [None] * 6
                for j in range(6):
                    s_check(
                        f"{name} {code} {dls} {taus} {j}",
                        o[j],
                        s[j],
                        max(sc[j], mp.mpf(10) ** -15 * max(sc)),
                    )
                    rows.append(
                        Row(
                            name,
                            [code, dl, tau, j],
                            o=o[j],
                            scale=sc[j],
                            x=x_value(xs[j], o[j], sc[j]),
                            out=j,
                            mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
                        )
                    )
        rows.append(err_row(name, [code, mp.mpf(-1), mp.mpf(1), 0], "InvalidInput:delta"))
        rows.append(err_row(name, [code, mp.mpf(1), mp.mpf(0), 0], "InvalidInput:tau"))
    return rows


def _pick(v: list | None, j: int) -> object:
    return None if v is None else v[j]


def fluids() -> dict:
    """Build the two test fluids with their computed critical points (float32-rounded)."""
    out = {}
    for code in F.FLUID:
        fl = F.fluid(code)
        crit = F.critical_point(fl)
        out[code] = F.fluid(code, {k: f32(v) for k, v in crit.items()})
        out[code]["exact_crit"] = crit
    return out


ALPHAR_DL = ["0", "0.01", "0.5", "1.0", "1.04", "2.0", "2.8"]
ALPHAR_TAU = ["0.5", "0.98", "1.0", "1.25", "2.0"]


def rows_alphar(fls: dict) -> list[Row]:
    """Alphar (fluid, delta, tau, out)."""
    rows = []
    for code, fl in fls.items():
        for dls in ALPHAR_DL:
            for taus in ALPHAR_TAU:
                dl, tau = f32(dls), f32(taus)
                with mp.workdps(F.DPS_O):
                    got = F.alphar_o(fl, dl, tau)

                def mirror(
                    m: M.Mirror, f: dict = fl, a: mp.mpf = dl, b: mp.mpf = tau
                ) -> list | None:
                    return m.alphar(f, m.c(a), m.c(b))

                if got is None:
                    rows.append(err_row("alphar", [code, dl, tau, 0], "NoValue", mirror))
                    continue
                o, sc = got
                s = F.alphar_s(fl, dl, tau, max(sc))
                xs = X.alphar(fl, float(dl), float(tau)) if dl > 0 else [None] * 6
                for j in range(6):
                    s_check(
                        f"alphar {code} {dls} {taus} {j}",
                        o[j],
                        s[j],
                        max(sc[j], mp.mpf(10) ** -15 * max(sc)),
                    )
                    rows.append(
                        Row(
                            "alphar",
                            [code, dl, tau, j],
                            o=o[j],
                            scale=sc[j],
                            x=x_value(xs[j], o[j], sc[j]),
                            out=j,
                            mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
                        )
                    )
        rows.append(err_row("alphar", [code, mp.mpf(-1), mp.mpf(1), 0], "InvalidInput:delta"))
    return rows


# ------------------------------------------------------------------------- state and solvers


def state_scales(fl: dict, t: mp.mpf, rho: mp.mpf, o: list) -> list:
    """|o| plus the magnitude of the terms of each property formula."""
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    _, i = F.alpha0_o(fl["ideal"], dl, tau)
    _, r = F.alphar_o(fl, dl, tau)
    big_r = fl["r"]
    rt = big_r * t
    x1, x2, x3 = dl * r[1], dl * dl * r[3], dl * tau * r[4]
    tat = tau * (i[2] + r[2])
    ctt = tau * tau * (i[5] + r[5])
    aa = i[0] + r[0]
    mags = [
        rho * rt * (1 + x1),
        1 + x1,
        rt * tat,
        rt * (1 + x1 + tat),
        big_r * (tat + aa),
        rt * aa,
        rt * (aa + 1 + x1),
        big_r * ctt,
        0,
        0,
        rt * (1 + 2 * x1 + x2),
        rho * big_r * (1 + x1 + x3),
        r[0] + 2 * x1,
    ]
    return [abs(v) + m for v, m in zip(o, mags, strict=True)]


def state_points(fl: dict) -> list:
    """(T, rho) points of the state rows, float32-exact."""
    tc, rc = fl["t_crit"], fl["rho_crit"]
    pts = []
    for tr in ["0.5", "0.8", "0.98", "1.02", "1.5", "3.0"]:
        pts.extend(
            (f32(tc * mp.mpf(tr)), f32(rc * mp.mpf(dr)))
            for dr in ["1e-4", "0.02", "0.3", "1.0", "1.5", "2.0", "2.5"]
        )
    return pts


def rows_state(fls: dict) -> list[Row]:
    """State (fluid, t, rho, out)."""
    rows = []
    for code, fl in fls.items():
        for t, rho in state_points(fl):
            with mp.workdps(F.DPS_O):
                o = F.state_o(fl, t, rho)

            def mirror(m: M.Mirror, f: dict = fl, a: mp.mpf = t, b: mp.mpf = rho) -> list | None:
                return m.state(f, m.c(a), m.c(b))

            if o == "NoValue":
                rows.append(err_row("state", [code, t, rho, 0], "NoValue", mirror))
                continue
            sc = state_scales(fl, t, rho, o)
            s = F.state_s(fl, t, rho)
            xs = X.state(fl, float(t), float(rho))
            for j in range(13):
                s_check(
                    f"state {code} {t} {rho} {j}",
                    o[j],
                    s[j],
                    max(sc[j], mp.mpf(10) ** -15 * max(sc)),
                )
                rows.append(
                    Row(
                        "state",
                        [code, t, rho, j],
                        o=o[j],
                        scale=sc[j],
                        x=x_value(xs[j], o[j], sc[j]),
                        out=j,
                        mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
                    )
                )
        rows.append(err_row("state", [code, mp.mpf(0), fl["rho_crit"], 0], "InvalidInput:t"))
        rows.append(err_row("state", [code, fl["t_crit"], mp.mpf(0), 0], "InvalidInput:rho"))
    return rows


SAT_TR = ["0.5", "0.7", "0.9", "0.97", "0.995"]


def saturations(fls: dict) -> dict:
    """Compute oracle saturation states (fluid, T ratio) -> (t, values, scales)."""
    out = {}
    for code, fl in fls.items():
        for tr in SAT_TR:
            t = f32(fl["t_crit"] * mp.mpf(tr))
            vals, sc = F.saturation_o(fl, t)
            res = F.saturation_s_residual(fl, t, vals[1], vals[2])
            if max(abs(res[0]), abs(res[1])) > S_TOL:
                msg = f"route S residual of saturation {code} {tr}: {res}"
                raise GeneratorError(msg)
            out[code, tr] = (t, vals, sc)
    return out


def rows_density(fls: dict, sats: dict) -> list[Row]:
    """density_pt (fluid, p, t, phase)."""
    rows = []
    for code, fl in fls.items():
        cases = []
        for tr in ["0.7", "0.9"]:
            t, vals, _ = sats[code, tr]
            cases += [(f32(vals[0] * mp.mpf(q)), t) for q in ["0.3", "0.9", "1.1", "3.0"]]
        for tr in ["1.1", "2.0"]:
            t = f32(fl["t_crit"] * mp.mpf(tr))
            cases += [(f32(fl["p_crit"] * mp.mpf(q)), t) for q in ["0.1", "1.0", "5.0"]]
        for p, t in cases:
            for phase in (0, 1, 2):
                got = F.density_o(fl, p, t, phase)

                def mirror(
                    m: M.Mirror, f: dict = fl, a: mp.mpf = p, b: mp.mpf = t, ph: int = phase
                ) -> object:
                    return m.density(f, m.c(a), m.c(b), ph)

                if got == "NoValue":
                    rows.append(err_row("density_pt", [code, p, t, phase], "NoValue", mirror))
                    continue
                rho, noise, _ = got
                res = F.density_s_residual(fl, p, t, rho)
                _, dp, _, _, _ = F.pressure_parts(fl, t, rho)
                s_check(f"density {code} {p} {t}", rho, rho - res * p / dp, abs(rho) + noise)
                try:
                    xv = X.density(fl, float(p), float(t), float(rho))
                except ValueError:
                    xv = None
                sc = abs(rho) + noise
                rows.append(
                    Row(
                        "density_pt",
                        [code, p, t, phase],
                        o=rho,
                        scale=sc,
                        x=x_value(xv, rho, sc),
                        mirror=mirror,
                    )
                )
        t = f32(fl["t_crit"] * mp.mpf("0.7"))
        rows.append(err_row("density_pt", [code, f32("1e12"), t, 2], "NoValue"))
        rows.append(err_row("density_pt", [code, mp.mpf(0), t, 2], "InvalidInput:p"))
        rows.append(err_row("density_pt", [code, f32("1e5"), mp.mpf(0), 2], "InvalidInput:t"))
    return rows


def sat_starts(vals: tuple) -> tuple:
    """Start densities near the oracle: 5 % of the gap outside on each side."""
    _, rl, rv = vals
    gap = rl - rv
    return f32(rl + gap / 20), f32(rv * (1 - gap / rl / 10))


def rows_saturation_t(fls: dict, sats: dict) -> list[Row]:
    """saturation_t (fluid, t, rho_l0, rho_v0, out)."""
    rows = []
    for (code, _tr), (t, vals, sc) in sats.items():
        fl = fls[code]
        rl0, rv0 = sat_starts(vals)
        try:
            xs = X.saturation_t(fl, float(t), float(rl0), float(rv0))
        except (ValueError, ArithmeticError):
            xs = [None] * 3

        def mirror(
            m: M.Mirror, f: dict = fl, a: mp.mpf = t, b: mp.mpf = rl0, c: mp.mpf = rv0
        ) -> list | None:
            return m.saturation_t(f, m.c(a), m.c(b), m.c(c))

        rows.extend(
            Row(
                "saturation_t",
                [code, t, rl0, rv0, j],
                o=vals[j],
                scale=abs(vals[j]) + sc[j],
                x=x_value(xs[j], vals[j], abs(vals[j]) + sc[j]),
                out=j,
                mono="up" if j in (0, 2) else "down",
                group=f"{code}.{j}",
                mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
            )
            for j in range(3)
        )
    for code, fl in fls.items():
        t, vals, _ = sats[code, "0.9"]
        rl0, rv0 = sat_starts(vals)
        rows.append(err_row("saturation_t", [code, fl["t_crit"], rl0, rv0, 0], "InvalidInput:t"))
        rows.append(err_row("saturation_t", [code, t, rv0, rl0, 0], "InvalidInput:rho_v0"))
        rows.append(err_row("saturation_t", [code, t, mp.mpf(0), rv0, 0], "InvalidInput:rho_l0"))
    return rows


def rows_saturation_p(fls: dict, sats: dict) -> list[Row]:
    """saturation_p (fluid, p, t0, rho_l0, rho_v0, out)."""
    rows = []
    for code, fl in fls.items():
        for tr in ["0.5", "0.7", "0.9", "0.97"]:
            t, vals, _ = sats[code, tr]
            p = f32(vals[0])
            t0 = f32(t * mp.mpf("1.002"))
            rl0, rv0 = sat_starts(vals)
            got, sc = F.saturation_p_o(fl, p, t, (vals[1], vals[2]))
            res = F.saturation_s_residual(fl, got[0], got[1], got[2])
            if max(abs(res[0]), abs(res[1])) > S_TOL:
                msg = f"route S residual of saturation_p {code} {tr}"
                raise GeneratorError(msg)
            try:
                xs = X.saturation_p(fl, float(p), float(t0), float(rl0), float(rv0))
            except (ValueError, ArithmeticError):
                xs = [None] * 3

            def mirror(m: M.Mirror, f: dict = fl, inputs: tuple = (p, t0, rl0, rv0)) -> list | None:
                a, b, c, d = inputs
                return m.saturation_p(f, m.c(a), m.c(b), m.c(c), m.c(d))

            for j in range(3):
                scale = abs(got[j]) + sc[j] * 1
                rows.append(
                    Row(
                        "saturation_p",
                        [code, p, t0, rl0, rv0, j],
                        o=got[j],
                        scale=scale,
                        x=x_value(xs[j], got[j], scale),
                        out=j,
                        mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
                    )
                )
        t, vals, _ = sats[code, "0.9"]
        rl0, rv0 = sat_starts(vals)
        rows.append(err_row("saturation_p", [code, fl["p_crit"], t, rl0, rv0, 0], "InvalidInput:p"))
        rows.append(
            err_row(
                "saturation_p", [code, f32(vals[0]), fl["t_crit"], rl0, rv0, 0], "InvalidInput:t0"
            )
        )
    return rows


ANC = [
    ("ancillary_pressure", 0, 1, "4e6", "up"),
    ("ancillary_liquid_density", 1, 2, "5000", "down"),
    ("ancillary_vapor_density", 2, 3, "5000", "up"),
]


def rows_ancillary() -> list[Row]:
    """ancillary_* (set, t_crit, x_crit, t)."""
    rows = []
    tc = f32("400")
    for name, kind, code, xc, mono in ANC:
        terms = F.ancillary_set(code)
        x_crit = f32(xc)
        for ts in ["40", "120", "200", "300", "360", "399", "399.99", "400"]:
            t = f32(ts)
            with mp.workdps(F.DPS_O):
                o, sc = F.ancillary_o(kind, terms, tc, x_crit, t)
            s_check(f"{name} {ts}", o, F.ancillary_s(kind, terms, tc, x_crit, t), sc)
            xv = X.ancillary(kind, terms, float(tc), float(x_crit), float(t))
            rows.append(
                Row(
                    name,
                    [code, tc, x_crit, t],
                    o=o,
                    scale=sc,
                    x=x_value(xv, o, sc),
                    mono=mono,
                    group=str(code),
                    mirror=lambda m, k=kind, ts_=terms, a=tc, b=x_crit, c=t: m.ancillary(
                        k, ts_, m.c(a), m.c(b), m.c(c)
                    ),
                )
            )
        rows.append(err_row(name, [code, tc, x_crit, f32("400.5")], "InvalidInput:t"))
        rows.append(err_row(name, [code, tc, x_crit, mp.mpf(0)], "InvalidInput:t"))
        rows.append(err_row(name, [code, mp.mpf(0), x_crit, f32("300")], "InvalidInput:t_crit"))
    return rows


VIRIAL_T = ["100", "200", "400", "800", "1600", "4000"]


def rows_virial(fls: dict) -> list[Row]:
    """virial_b, virial_c (fluid, t) and boyle_temperature (fluid, t_lo, t_hi)."""
    rows = []
    for code, fl in fls.items():
        for ts in VIRIAL_T:
            t = f32(ts)
            with mp.workdps(F.DPS_O):
                o, sc = F.virial_o(fl, t)
            s = F.virial_s(fl, t)
            xs = X.virial(fl, float(t))
            for j, name in enumerate(["virial_b", "virial_c"]):
                s_check(f"{name} {code} {ts}", o[j], s[j], max(sc[j], mp.mpf(10) ** -15 * max(sc)))
                rows.append(
                    Row(
                        name,
                        [code, t],
                        o=o[j],
                        scale=sc[j],
                        x=x_value(xs[j], o[j], sc[j]),
                        mono="up" if j == 0 else "-",
                        group=str(code),
                        mirror=lambda m, f=fl, a=t, j=j: m.virial(f, m.c(a))[j],
                    )
                )
        rows.extend(
            err_row(name, [code, mp.mpf(0)], "InvalidInput:t") for name in ("virial_b", "virial_c")
        )
        lo, hi = f32("300"), f32("3000")
        got = F.boyle_o(fl, lo, hi)
        if got == "NoValue":
            msg = f"no Boyle temperature of fluid {code} in [300, 3000]"
            raise GeneratorError(msg)
        t, noise = got
        xv = X.boyle(fl, float(lo), float(hi))
        rows.append(
            Row(
                "boyle_temperature",
                [code, lo, hi],
                o=t,
                scale=abs(t) + noise,
                x=x_value(xv, t, abs(t) + noise),
                mirror=lambda m, f=fl, a=lo, b=hi: m.boyle(f, m.c(a), m.c(b)),
            )
        )
        rows.append(err_row("boyle_temperature", [code, f32("100"), f32("200")], "NoValue"))
        rows.append(err_row("boyle_temperature", [code, hi, lo], "InvalidInput:t_hi"))
    return rows


def rows_flash(fls: dict, sats: dict) -> list[Row]:
    """flash_pt (fluid, p, t, out): 0 rho, 1 phase code, 2 + j the state output j."""
    rows = []
    for code, fl in fls.items():
        cases = []
        for tr in ["0.7", "0.9"]:
            t, vals, _ = sats[code, tr]
            cases += [(f32(vals[0] * mp.mpf(q)), t) for q in ["0.5", "2.0"]]
        for tr, q in [("1.1", "0.5"), ("1.1", "2.0"), ("2.0", "5.0")]:
            cases.append((f32(fl["p_crit"] * mp.mpf(q)), f32(fl["t_crit"] * mp.mpf(tr))))
        for p, t in cases:
            rho, noise, _ = F.density_o(fl, p, t, 2)
            with mp.workdps(F.DPS_O):
                st = F.state_o(fl, t, rho)
            sc = state_scales(fl, t, rho, st)
            ph = 2 if t > fl["t_crit"] and p > fl["p_crit"] else 0 if rho > fl["rho_crit"] else 1
            outs = [(rho, abs(rho) + noise), (mp.mpf(ph), mp.mpf(ph))]
            outs += list(zip(st, sc, strict=True))

            def mirror(m: M.Mirror, f: dict = fl, a: mp.mpf = p, b: mp.mpf = t) -> list | None:
                return m.flash(f, m.c(a), m.c(b))

            for j, (o, scale) in enumerate(outs):
                rows.append(
                    Row(
                        "flash_pt",
                        [code, p, t, j],
                        o=o,
                        scale=scale,
                        out=j,
                        mirror=lambda m, f=mirror, j=j: _pick(f(m), j),
                    )
                )
        rows.append(err_row("flash_pt", [code, mp.mpf(0), fl["t_crit"], 0], "InvalidInput:p"))
    return rows


# ------------------------------------------------------------------------------- the output


def num(v: object) -> str:
    """Format a number in the shortest form that reads back to the same float64 (repr)."""
    return repr(float(v))


def finish(rows: list[Row], tname: str, stats: dict) -> list[str]:
    """Measure the mirror in the type, set k per (function, out) and format the lines."""
    m = TYPES[tname]
    eps = float(m.eps)
    worst: dict = {}
    keep = []
    for r in rows:
        if r.error is None and 0 < float(r.scale) < TINY[tname]:
            stats["tiny " + tname] = stats.get("tiny " + tname, 0) + 1
            continue
        mv = r.mirror(m) if r.mirror is not None else None
        if r.error is not None:
            if r.error == "NoValue" and mv is not None and tname == "f64":
                msg = f"mirror gives a value on a NoValue row: {r.function} {r.args}"
                raise GeneratorError(msg)
            keep.append((r, None))
            continue
        if mv is None or not math.isfinite(float(mv)):
            if tname == "f64":
                msg = f"f64 mirror gives no value: {r.function} {r.args}"
                raise GeneratorError(msg)
            stats["dropped " + tname] = stats.get("dropped " + tname, 0) + 1
            continue
        unit = eps * float(r.scale)
        e = (
            abs(float(mv) - float(r.o)) / unit
            if unit > 0
            else (0 if float(mv) == float(r.o) else math.inf)
        )
        if not math.isfinite(e):
            msg = f"{tname} mirror is not exact on a zero row: {r.function} {r.args}"
            raise GeneratorError(msg)
        key = (r.function, r.out)
        worst[key] = max(worst.get(key, 0.0), e)
        keep.append((r, e))
    kmap = {key: max(K_FLOOR, 2 ** math.ceil(math.log2(max(4 * w, 1)))) for key, w in worst.items()}
    lines = _format_rows(keep, tname, stats, kmap, eps)
    stats["k " + tname] = {f"{f}/{o}": k for (f, o), k in sorted(kmap.items())}
    return lines


def _format_rows(keep: list, tname: str, stats: dict, kmap: dict, eps: float) -> list[str]:
    """Format retained rows and count bounds that are too loose."""
    lines = []
    for r, _ in keep:
        args = [num(a) for a in r.args] + ["-"] * (7 - len(r.args))
        if r.error is not None:
            lines.append("\t".join([r.function, *args, r.error, "-", "-", "-", "-", "-", "-"]))
            continue
        k = kmap[r.function, r.out]
        if float(r.o) != 0 and k * eps * float(r.scale) > USELESS * abs(float(r.o)):
            stats["useless " + tname] = stats.get("useless " + tname, 0) + 1
            continue
        x = "-" if r.x is None else num(r.x)
        lines.append(
            "\t".join([r.function, *args, "-", num(r.o), num(r.scale), str(k), x, r.mono, r.group])
        )
    return lines


def header(tname: str, date: str, stats: dict, n: int) -> list[str]:
    """Build the header lines of a fixture file."""
    eps = "2^-52" if tname == "f64" else "2^-23"
    ks = stats["k " + tname]
    by_fn: dict = {}
    for key, k in ks.items():
        f = key.split("/")[0]
        by_fn[f] = max(by_fn.get(f, 0), k)
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python "
            f"{platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# type: {tname}; eps = {eps}; {n} data rows; "
            "arguments a1..a7 in the order of the fixture key "
            "(spec files); codes: set and fluid codes of tests/fixtures/cases.tsv; phase 0 "
            "liquid, 1 vapor, 2 stable; "
            "out = the output code of the spec"
        ),
        (
            "# inputs are float32-exact (the same in both files); route O: mpmath at 60 "
            "digits of the method "
            "formulas (tools/oracle/formulas.py); route S: mpmath.diff of the value-only "
            "Helmholtz functions at "
            "110 digits (and the defining equations of the solvers) agrees within 1e-30 * scale"
        ),
        (
            "# bound: |y - o| <= k * eps * scale; scale = |o| plus the magnitude of the "
            "terms of the formula "
            "(sums), or plus the propagated evaluation noise (solvers); a row with scale 0 "
            "must give exactly o"
        ),
        (
            "# k: per function and output code, the smallest power of two at least 4 times "
            "the largest error of "
            "the float mirror of the stated method (tools/oracle/mirror.py) in this type, at "
            "least 16"
        ),
        (
            "# route X: numpy float64 textbook forms and scipy brentq/fsolve "
            "(tools/oracle/routex.py) where "
            "within 1e-9 * scale of o; check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# route P: mono up/down over the rows of one group in file order: no step "
            "against the direction "
            "larger than 2 * k * eps * scale"
        ),
        (
            "# error: NoValue or InvalidInput:<argument name>; rows where the f32 mirror "
            "gives no value, or where "
            f"k * eps * scale > {USELESS} |o|, are not written "
            f"(counts: dropped {stats.get('dropped ' + tname, 0)}, "
            f"useless {stats.get('useless ' + tname, 0)}; scale below {TINY[tname]} (underflow), "
            f"tiny {stats.get('tiny ' + tname, 0)})"
        ),
        "# k by function: " + ", ".join(f"{f} {k}" for f, k in by_fn.items()),
        "\t".join(COLUMNS),
    ]


def cases_lines(date: str, fls: dict) -> list[str]:
    """Format every made-up set and the two fluids for tests/fixtures/cases.tsv."""
    out = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; "
            "the made-up coefficient sets"
        ),
        (
            "# values are float32-exact; a term is a comma-separated group of fields; terms are "
            "separated by ';'"
        ),
        (
            "# ideal: a1,a2,c | power n,t | planck v,theta; power: n,d,t,l,gamma; gauss: "
            "n,d,t,eta,beta,gamma,epsilon;"
        ),
        (
            "# nonanalytic: n,a,b,beta,big_a,big_b,big_c,big_d; ancillary: n,t; fluid: the "
            "scalar fields and the set codes"
        ),
        "# test inputs only: no set belongs to a real fluid",
        "kind\tcode\tfield\tvalues",
    ]

    def grp(terms: list) -> str:
        return ";".join(",".join(num(v) for v in term) for term in terms) or "-"

    for code in F.IDEAL:
        s = F.ideal_set(code)
        out.append(f"ideal\t{code}\tconst\t{num(s['a1'])},{num(s['a2'])},{num(s['c'])}")
        out.append(f"ideal\t{code}\tpower\t{grp(s['power'])}")
        out.append(f"ideal\t{code}\tplanck\t{grp(s['planck'])}")
    for kind in ("power", "gauss", "nonanalytic"):
        out.extend(f"{kind}\t{code}\tterms\t{grp(SETS[kind](code))}" for code in SET_CODES[kind])
    out.extend(f"ancillary\t{code}\tterms\t{grp(F.ancillary_set(code))}" for code in F.ANCILLARY)
    for code, fl in fls.items():
        spec = F.FLUID[code]
        out.extend(
            f"fluid\t{code}\t{k}\t{num(fl[k])}"
            for k in (
                "t_red",
                "rho_red",
                "r",
                "molar_mass",
                "t_crit",
                "p_crit",
                "rho_crit",
                "rho_max",
            )
        )
        out.extend(
            f"fluid\t{code}\t{k}\t{spec[k]}" for k in ("ideal", "power", "gauss", "nonanalytic")
        )
    return out


def write(path: Path, lines: list[str]) -> None:
    """Write lines with a final newline."""
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    """Generate every fixture file and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mp.mp.dps = F.DPS_O
    fls = fluids()
    sats = saturations(fls)
    rows = rows_alpha0()
    for kind in ("power", "gauss", "nonanalytic"):
        rows += rows_terms(kind)
    rows += rows_alphar(fls)
    rows += rows_state(fls)
    rows += rows_density(fls, sats)
    rows += rows_saturation_t(fls, sats)
    rows += rows_saturation_p(fls, sats)
    rows += rows_ancillary()
    rows += rows_virial(fls)
    rows += rows_flash(fls, sats)
    stats: dict = {}
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for tname, fname in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        body = finish(rows, tname, stats)
        write(FIX / fname, header(tname, date, stats, len(body)) + body)
        counts[fname] = len(body)
    cases = cases_lines(date, fls)
    write(FIX / "cases.tsv", cases)
    counts["cases.tsv"] = len(cases) - 6
    man = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for fname in ("values.tsv", "values_f32.tsv", "cases.tsv"):
        p = FIX / fname
        man.append(
            f"{hashlib.sha256(p.read_bytes()).hexdigest()} {counts[fname]} tests/fixtures/{fname}"
        )
    for src in SOURCES:
        p = HERE / src
        man.append(f"{hashlib.sha256(p.read_bytes()).hexdigest()} 0 tools/oracle/{src}")
    write(FIX / "MANIFEST", man)
    for k, v in stats.items():
        print(k, v)
    print("rows:", counts)
    return 0


if __name__ == "__main__":
    sys.exit(main())
