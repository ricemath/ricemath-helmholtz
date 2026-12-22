"""Generate water viscosity references from IAPWS R12-08, read directly.

Attribution: International Association for the Properties of Water and Steam.
Tables 1-3 and equations (10)-(21a); verification from tables 4-5.
No crate code is imported or called. O is mpmath 80 digits, X is float64 math.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import sys
from typing import TYPE_CHECKING, Any

import mpmath as mp

if TYPE_CHECKING:
    from types import ModuleType

Number = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
# R12-08 table 2, sparse (i,j,coefficient), read: direct.
H = """0 0 .520094;1 0 .0850895;2 0 -1.08374;3 0 -.289555;
0 1 .222531;1 1 .999115;2 1 1.88797;3 1 1.26613;5 1 .120573;
0 2 -.281378;1 2 -.906851;2 2 -.772479;3 2 -.489837;4 2 -.257040;
0 3 .161913;1 3 .257399;0 4 -.0325372;3 4 .0698452;
4 5 .00872102;3 6 -.00435673;5 6 -.000593264"""


def base(t: Number, rho: Number, ctx: ModuleType) -> Number:
    """Evaluate the literal double sum in R12-08 (11)-(12)."""
    n = mp.mpf if ctx is mp else float
    tr, r = t / n("647.096"), rho / n(322)
    gas = sum(n(v) / tr**i for i, v in enumerate(("1.67752", "2.20462", ".6366564", "-.241605")))
    exponent = 0
    for entry in H.split(";"):
        i, j, h = entry.split()
        exponent += n(h) * (1 / tr - 1) ** int(i) * (r - 1) ** int(j)
    return n(".0001") * ctx.sqrt(tr) / gas * ctx.exp(r * exponent)


def length(
    t: Number, rho: Number, derivative: Number, reference: Number, ctx: ModuleType
) -> Number:
    """Correlation length from (20)-(21a), table 3, read: direct."""
    n = mp.mpf if ctx is mp else float
    chi = rho / n(322) * (n("22064000") / 322) * (derivative - reference * n("970.644") / t)
    return n(".13") * (max(n(0), chi) / n(".06")) ** (n(".630") / n("1.239"))


def enhanced(
    t: Number, rho: Number, derivative: Number, reference: Number, ctx: ModuleType
) -> Number:
    """Viscosity from (14)-(19), with acos as printed in the release."""
    n = mp.mpf if ctx is mp else float
    xi = length(t, rho, derivative, reference, ctx)
    a, b = xi / n("1.9"), xi / n("1.1")
    if xi <= n(".3817016416"):
        y = a * b**5 / 5 * (1 - a + a * a - n(765) / 504 * b * b)
    else:
        psi = ctx.acos(1 / ctx.sqrt(1 + b * b))
        w = ctx.sqrt(abs((a - 1) / (a + 1))) * ctx.tan(psi / 2)
        ell = ctx.log((1 + w) / (1 - w)) if a > 1 else 2 * ctx.atan(w)
        y = (
            ctx.sin(3 * psi) / 12
            - ctx.sin(2 * psi) / (4 * a)
            + (1 - n(5) / 4 * a * a) * ctx.sin(psi) / (a * a)
            - ((1 - n(3) / 2 * a * a) * psi - abs(a * a - 1) ** n("1.5") * ell) / (a**3)
        )
    return base(t, rho, ctx) * ctx.exp(n(".068") * y)


def header(generator: str, date: str) -> str:
    """Describe actual environment and fixed precision-dependent bounds."""
    return (
        f"# generator: tools/oracle/{generator}.py 1.0; date {date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}\n"
        "# O: 80-digit mpmath; X: Python math float64 of release formulas; "
        "bound: relative 2e-11 f64, 2e-4 f32 (cancellation and input rounding)\n"
    )


@mp.workdps(80)
def main() -> None:
    """Check the printed values and write independent generated references."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = [
        header("gen_water_viscosity", args.date),
        "function\tt\trho\tdrho_dp\tdrho_dp_ref\to\tx\trel64\trel32\n",
    ]
    # R12-08 table 4 inputs and rounded published results in microPa s.
    points = [
        ("298.15", "998", "889.735100"),
        ("298.15", "1200", "1437.649467"),
        ("373.15", "1000", "307.883622"),
        ("433.15", "1", "14.538324"),
        ("433.15", "1000", "217.685358"),
        ("873.15", "1", "32.619287"),
        ("873.15", "100", "35.802262"),
        ("873.15", "600", "77.430195"),
        ("1173.15", "1", "44.217245"),
        ("1173.15", "100", "47.640433"),
        ("1173.15", "400", "64.154608"),
    ]
    for ts, rs, printed in points:
        t, r = mp.mpf(ts), mp.mpf(rs)
        value = base(t, r, mp)
        if abs(value * 10**6 - mp.mpf(printed)) > mp.mpf(".0000005"):
            message = "R12-08 table 4 verification failed"
            raise ValueError(message)
        x = base(float(t), float(r), math)
        lines.append(
            f"water_viscosity\t{t}\t{r}\t0\t0\t{float(value):.17g}\t{x:.17g}\t2e-11\t2e-4\n"
        )
    # Table 5 supplies rounded xi, not EOS derivatives. Invert (20)-(21a)
    # to exercise all six published correlation lengths with caller inputs.
    for rs, xs, factor in (
        (122, ".309247", "1.00000289"),
        (222, "1.571405", "1.00375120"),
        (272, "5.266522", "1.03416789"),
        (322, "16.590209", "1.09190440"),
        (372, "5.603768", "1.03665871"),
        (422, "1.876244", "1.00596332"),
    ):
        xi, t, r = mp.mpf(xs), mp.mpf("647.35"), mp.mpf(rs)
        d = (
            mp.mpf(".06")
            * (xi / mp.mpf(".13")) ** (mp.mpf("1.239") / mp.mpf(".630"))
            / (r / 322)
            / (mp.mpf(22064000) / 322)
        )
        value = enhanced(t, r, d, mp.mpf(0), mp)
        if abs(value / base(t, r, mp) - mp.mpf(factor)) > mp.mpf("2e-8"):
            message = "R12-08 table 5 enhancement verification failed"
            raise ValueError(message)
        x = enhanced(float(t), float(r), float(d), 0.0, math)
        lines.append(
            f"water_viscosity_enhanced\t{t}\t{r}\t{float(d):.17g}\t0\t{float(value):.17g}\t{x:.17g}\t2e-11\t2e-4\n"
        )
    # Exercise clipping, dilute gas, branch junction and qC*xi = 1.
    for xi in ("0", ".3817016415", ".3817016417", "1.9", "100"):
        d = (
            mp.mpf(".06")
            * (mp.mpf(xi) / mp.mpf(".13")) ** (mp.mpf("1.239") / mp.mpf(".630"))
            / (mp.mpf(22064000) / 322)
        )
        value = enhanced(mp.mpf("647.35"), mp.mpf(322), d, mp.mpf(0), mp)
        x = enhanced(647.35, 322.0, float(d), 0.0, math)
        lines.append(
            f"water_viscosity_enhanced\t647.35\t322\t{float(d):.17g}\t0\t{float(value):.17g}\t{x:.17g}\t2e-11\t2e-4\n"
        )
    (ROOT / "tests/data/water_viscosity.tsv").write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
