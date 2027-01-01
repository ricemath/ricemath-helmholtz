"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Imports the oracle modules of tools/oracle/ (read only) and writes
tests/sverif/generated/fresh_points.tsv. Columns: function, a1..a7, oracle value (17 digits),
scale, upstream value or `-`. Inputs are float32-exact, so one file serves f64 and f32.
Route X (the upstream code of PROVENANCE.md) is used only with `--upstream-src PATH`; the
code of that path is not imported here (CoolProp and thermo are not read), so the column stays `-`.

Run from the repository root: python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
ORACLE = ROOT / "tools" / "oracle"


sys.path.insert(0, str(ORACLE))  # python -I does not put the oracle folder on the path

importlib.import_module("mirror")
G = importlib.import_module("gen_fixtures")
F = importlib.import_module("formulas")

mp = F.mp

DELTAS = ["0.0000013", "0.00137", "0.0731", "0.731", "1.37", "2.49"]
TAUS = ["0.0537", "0.371", "1.37", "7.31", "19.9"]
ANC_T = ["77.3", "255.5", "380.25", "399.5", "399.9995"]
ANC = [
    ("ancillary_pressure", 0, 1, "4e6"),
    ("ancillary_liquid_density", 1, 2, "5000"),
    ("ancillary_vapor_density", 2, 3, "5000"),
]
VIRIAL_T = ["150.5", "310.25", "650.5", "1234.5", "2500.5", "3500.25"]


def fixture_keys() -> set:
    """Return (function, float inputs) of every row of tests/fixtures/values*.tsv."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            args = tuple(float(v) for v in c[1:8] if v != "-")
            keys.add((c[0], args))
    return keys


def num(v: object) -> str:
    """Return 17 significant digits."""
    return mp.nstr(v, 17, min_fixed=-30, max_fixed=30)


def collect(add: Callable[..., None]) -> None:
    """Call add(name, args, oracle, scale) for every fresh point."""
    for code in F.IDEAL:
        ideal = F.ideal_set(code)
        for d in DELTAS:
            for t in TAUS:
                dl, tau = F.f32(d), F.f32(t)
                v, s = F.alpha0_o(ideal, dl, tau)
                for j in range(6):
                    add("alpha0", [code, dl, tau, j], v[j], s[j])
    planck_points(add)
    for name, kind, code, xc in ANC:
        terms = F.ancillary_set(code)
        tc, xcr = F.f32("400"), F.f32(xc)
        for ts in ANC_T:
            t = F.f32(ts)
            o, sc = F.ancillary_o(kind, terms, tc, xcr, t)
            add(name, [code, tc, xcr, t], o, sc)
    for code in (1, 2):
        fl = F.fluid(code)
        for ts in VIRIAL_T:
            t = F.f32(ts)
            o, sc = F.virial_o(fl, t)
            add("virial_b", [code, t], o[0], sc[0])
            add("virial_c", [code, t], o[1], sc[1])


def planck_points(add: Callable[..., None]) -> None:
    """Check the small and large Planck-Einstein arguments independently."""
    # Set 3 has theta=40 exactly: these probe theta*tau from about 1e-12 to 2000.
    ideal = F.ideal_set(3)
    for ts in ("2.5e-14", "2.5e-8", "0.0003125", "0.025", "0.5", "20", "50"):
        d, t = F.f32("0.731"), F.f32(ts)
        o, sc = F.alpha0_o(ideal, d, t)
        check = F.alpha0_s(ideal, d, t)
        for j in range(6):
            G.s_check("Planck-Einstein limit", o[j], check[j], sc[j])
            add("alpha0", [3, d, t, j], o[j], sc[j])


def derivatives(add: Callable[..., None]) -> None:
    """Check O against independent value differentiation before emitting term rows."""
    grid = [
        ("0", "0.537"),
        ("0.0137", "0.731"),
        ("0.731", "1.37"),
        ("1.3701", "0.537"),
        ("3.49", "2.731"),
        ("1.00000011920928955078125", "1.00010001659393310546875"),
    ]
    for kind, sets, get in (
        ("power", F.POWER, F.power_set),
        ("gauss", F.GAUSS, F.gauss_set),
        ("nonanalytic", F.NONANALYTIC, F.nonanalytic_set),
    ):
        for code in sets:
            terms = get(code)
            for ds, ts in grid:
                d, t = F.f32(ds), F.f32(ts)
                o, sc = F.terms_o(kind, terms, d, t)
                check = F.terms_s(kind, terms, d, t)
                for j in range(6):
                    G.s_check(kind, o[j], check[j], sc[j])
                    scale = sc[j]
                    if kind == "gauss":
                        # exp propagates absolute argument error as relative output error.
                        # Include the argument magnitudes; a fixed relative bound alone
                        # is not uniform in the tails of a Gaussian.
                        scale += sum(
                            abs(F.gauss_term_o(term, d, t)[j])
                            * (term[3] * (d - term[6]) ** 2 + term[4] * (t - term[5]) ** 2)
                            for term in terms
                        )
                    add(kind + "_terms", [code, d, t, j], o[j], scale)


def residual_points(add: Callable[..., None], code: int, fl: dict) -> None:
    """Residual derivatives checked by value differentiation."""
    for ds, ts in (
        ("0", "0.537"),
        ("0.0137", "0.731"),
        ("0.731", "1.37"),
        ("1.3701", "0.537"),
        ("2.49", "2.731"),
    ):
        d, t = F.f32(ds), F.f32(ts)
        o, sc = F.alphar_o(fl, d, t)
        check = F.alphar_s(fl, d, t)
        for j in range(6):
            G.s_check("alphar", o[j], check[j], sc[j])
            add("alphar", [code, d, t, j], o[j], sc[j])


def state_points(add: Callable[..., None], code: int, fl: dict) -> None:
    """State properties checked by dimensional energy differentiation."""
    for tr in ("0.537", "0.873", "1.373", "2.731"):
        t = F.f32(fl["t_crit"] * mp.mpf(tr))
        for dr in ("0.000137", "0.0317", "2.37"):
            rho = F.f32(fl["rho_crit"] * mp.mpf(dr))
            o = F.state_o(fl, t, rho)
            if o == "NoValue":
                continue
            sc = G.state_scales(fl, t, rho, o)
            check = F.state_s(fl, t, rho)
            for j in range(13):
                G.s_check("state", o[j], check[j], sc[j])
                add("state", [code, t, rho, j], o[j], sc[j])


def saturation_points(add: Callable[..., None], code: int, fl: dict) -> None:
    """Coexistence checked by independent pressure and Gibbs residuals."""
    for tr in ("0.637", "0.873", "0.9937"):
        t = F.f32(fl["t_crit"] * mp.mpf(tr))
        sat, sc = F.saturation_o(fl, t)
        residual = F.saturation_s_residual(fl, t, sat[1], sat[2])
        for r in residual:
            G.s_check("saturation residual", r, 0, mp.mpf(1))
        gap = sat[1] - sat[2]
        rl, rv = F.f32(sat[1] + gap / 50), F.f32(sat[2] - gap / 50)
        if rv <= 0:
            rv = F.f32(sat[2] * mp.mpf("0.98"))
        for j in range(3):
            add("saturation_t", [code, t, rl, rv, j], sat[j], sc[j])
        p = F.f32(sat[0])
        t0 = F.f32(t * mp.mpf("1.001"))
        o, sc = F.saturation_p_o(fl, p, t0, (rl, rv))
        for j in range(3):
            add("saturation_p", [code, p, t0, rl, rv, j], o[j], sc[j])


def density_points(add: Callable[..., None], code: int, fl: dict) -> None:
    """Roots checked by independent pressure residuals."""
    for tr, pr in (("0.873", "0.0317"), ("0.873", "1.731"), ("1.373", "2.731")):
        t, p = F.f32(fl["t_crit"] * mp.mpf(tr)), F.f32(fl["p_crit"] * mp.mpf(pr))
        for phase in range(3):
            rho, noise, _ = F.density_o(fl, p, t, phase)
            G.s_check("density residual", F.density_s_residual(fl, p, t, rho), 0, mp.mpf(1))
            add("density_pt", [code, p, t, phase], rho, abs(rho) + noise)
            if phase == 2:
                st = F.state_o(fl, t, rho)
                scales = G.state_scales(fl, t, rho, st)
                ph = 2 if t > fl["t_crit"] and p > fl["p_crit"] else int(rho <= fl["rho_crit"])
                outputs = [(rho, abs(rho) + noise), (mp.mpf(ph), mp.mpf(1))]
                for j, value in enumerate(st):
                    slope = mp.diff(lambda r, j=j, t=t: F.state_o(fl, t, r)[j], rho)
                    outputs.append((value, scales[j] + abs(slope) * noise))
                for j, (value, scale) in enumerate(outputs):
                    add("flash_pt", [code, p, t, j], value, scale)


def fluid_points(add: Callable[..., None]) -> None:
    """Emit residual, state and solver values from independent equations."""
    for code, fl in G.fluids().items():
        residual_points(add, code, fl)
        state_points(add, code, fl)
        saturation_points(add, code, fl)
        density_points(add, code, fl)
        o = F.boyle_o(fl, F.f32("317.5"), F.f32("3217.5"))
        if isinstance(o, str):
            msg = "fresh Boyle bracket must contain a root"
            raise TypeError(msg)
        add("boyle_temperature", [code, F.f32("317.5"), F.f32("3217.5")], *o)


def main() -> int:
    """Write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", default=None)
    ns = ap.parse_args()
    used = fixture_keys()
    rows: list[str] = []

    def add(name: str, args: list, o: object, sc: object) -> None:
        key = (name, tuple(float(a) for a in args))
        if key in used:
            return
        pad = ["-"] * (7 - len(args))
        rows.append("\t".join([name, *[num(a) for a in args], *pad, num(o), num(sc), "-"]))

    with mp.workdps(F.DPS_O):
        collect(add)
        derivatives(add)
        fluid_points(add)
    up = "none" if ns.upstream_src is None else "not-imported"
    head = (
        f"# generator: tools/sverif/fresh_points.py {ns.date} mpmath {mp.__version__} upstream {up}"
    )
    cols = "# function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\toracle\tscale\tupstream"
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join([head, cols, *rows]) + "\n")
    print(f"{len(rows)} rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
