"""Generate water conductivity references from IAPWS R15-11, read directly.

Attribution: International Association for the Properties of Water and Steam.
Equations (15)-(24), tables 1-4; caller inputs for enhancement are synthetic.
No crate code is imported or called. O: mpmath 80 digits; X: float64 math.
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

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_water_viscosity import header, length

Number = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
# R15-11 table 2, rows i and columns j, read: direct.
L = """1.60397357 -.646013523 .111443906 .102997357 -.0504123634 .00609859258;
2.33771842 -2.78843778 1.53616167 -.463045512 .0832827019 -.00719201245;
2.19650529 -4.54580785 3.55777244 -1.40944978 .275418278 -.0205938816;
-1.21051378 1.60812989 -.621178141 .0716373224 0 0;
-2.7203370 4.57586331 -3.18369245 1.1168348 -.19268305 .012913842"""


def base(t: Number, rho: Number, ctx: ModuleType) -> Number:
    """Literal double sum from (16)-(17), independent of Rust Horner evaluation."""
    n = mp.mpf if ctx is mp else float
    tr, r = t / n("647.096"), rho / n(322)
    gas = sum(
        n(v) / tr**k
        for k, v in enumerate(
            (".002443221", ".01323095", ".006770357", "-.003454586", ".0004096266")
        )
    )
    exponent = sum(
        n(v) * (1 / tr - 1) ** i * (r - 1) ** j
        for i, row in enumerate(L.split(";"))
        for j, v in enumerate(row.split())
    )
    return n(".001") * ctx.sqrt(tr) / gas * ctx.exp(r * exponent)


def enhanced(values: list[Number], ctx: ModuleType) -> Number:
    """R15-11 (18)-(24), including explicit small-y cutoff (21)."""
    n = mp.mpf if ctx is mp else float
    t, rho, cp, cv, mu, derivative, reference = values
    y = length(t, rho, derivative, reference, ctx) / n(".40")
    result = base(t, rho, ctx)
    if y < n("1.2e-7") or rho == 0:
        return result
    r = rho / n(322)
    z = (
        2
        / (ctx.pi * y)
        * (
            (1 - cv / cp) * ctx.atan(y)
            + cv / cp * y
            - (1 - ctx.exp(-1 / (1 / y + y * y / (3 * r * r))))
        )
    )
    return (
        result
        + n(".001")
        * n("177.8514")
        * r
        * (cp / n("461.51805"))
        * (t / n("647.096"))
        / (mu / n(".000001"))
        * z
    )


@mp.workdps(80)
def main() -> None:
    """Verify table 4 and emit scientific-enhancement test cases."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = [
        header("gen_water_conductivity", args.date),
        "function\tt\trho\tcp\tcv\tviscosity\tdrho_dp\tdrho_dp_ref\to\tx\trel64\trel32\n",
    ]
    for ts, rs, printed in (
        ("298.15", "0", "18.4341883"),
        ("298.15", "998", "607.712868"),
        ("298.15", "1200", "799.038144"),
        ("873.15", "0", "79.1034659"),
    ):
        t, r = mp.mpf(ts), mp.mpf(rs)
        value = base(t, r, mp)
        if abs(value * 1000 - mp.mpf(printed)) > mp.mpf(".0000005"):
            message = "R15-11 table 4 verification failed"
            raise ValueError(message)
        x = base(float(t), float(r), math)
        lines.append(
            f"water_conductivity\t{t}\t{r}\t4200\t4000\t.001\t0\t0\t{float(value):.17g}\t{x:.17g}\t2e-11\t2e-4\n"
        )
    # Caller inputs deliberately synthetic: no water EOS data is shipped.
    for rho in ("0", "1", "122", "322", "750"):
        for derivative in ("0", "1e-20", ".00001", ".001", "1"):
            texts = ("647.35", rho, "10000", "3000", ".00004", derivative, ".000001")
            values = [mp.mpf(v) for v in texts]
            value = enhanced(values, mp)
            x = enhanced([float(v) for v in values], math)
            fields = "\t".join(texts)
            lines.append(
                f"water_conductivity_enhanced\t{fields}\t{float(value):.17g}\t{x:.17g}\t2e-11\t2e-4\n"
            )
    (ROOT / "tests/data/water_conductivity.tsv").write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
