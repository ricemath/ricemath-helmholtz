"""Generate critical-point and saturation references: O at 60 digits, X scipy fsolve."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
optimize = importlib.import_module("scipy.optimize")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
X = importlib.import_module("routex")
OUT = HERE.parent.parent / "tests" / "data" / "critical_point.tsv"


def critical_x(fl: dict, t: float, rho: float) -> list:
    """Solve dp/drho = d2p/drho2 = 0 with float64 textbook derivatives (route X)."""

    def stiff(d: float, temp: float) -> float:
        r = X.alphar(fl, d, float(fl["t_red"]) / temp)
        return 1 + 2 * d * r[1] + d * d * r[3]

    def eqs(v: list) -> list:
        temp, d = v
        h = 1e-4 * d
        return [stiff(d, temp), (stiff(d + h, temp) - stiff(d - h, temp)) / (2 * h)]

    t_x, d_x = optimize.fsolve(eqs, [t, rho / float(fl["rho_red"])], xtol=1e-12)
    return [t_x, d_x * float(fl["rho_red"])]


def saturation_x(fl: dict, t: float, rho_l: float, rho_v: float) -> list:
    """Solve equal pressure and Gibbs energy with float64 derivatives (route X)."""
    rr, tau = float(fl["rho_red"]), float(fl["t_red"]) / t

    def jk(d: float) -> tuple:
        r = X.alphar(fl, d, tau)
        return d * (1 + d * r[1]), d * r[1] + r[0] + float(mp.log(d))

    def eqs(v: list) -> list:
        a, b = jk(v[0]), jk(v[1])
        return [a[0] - b[0], a[1] - b[1]]

    dl, dv = optimize.fsolve(eqs, [rho_l / rr, rho_v / rr], xtol=1e-13)
    r = X.alphar(fl, dv, tau)
    p = dv * rr * float(fl["r"]) * t * (1 + dv * r[1])
    return [p, dl * rr, dv * rr]


def main() -> None:
    """Write the generated table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = []
    for code in F.FLUID:
        fl = F.fluid(code)
        with mp.workdps(60):
            crit = F.critical_point(fl)
            o = [crit["t_crit"], crit["rho_crit"]]
            x = critical_x(fl, float(o[0]) * 1.001, float(o[1]) * 1.001)
            rows += [["critical_point", code, 0, i, o[i], x[i]] for i in range(2)]
            full = F.fluid(code, crit)
            for ratio in ("0.6", "0.8", "0.95"):
                t = F.f32(crit["t_crit"] * mp.mpf(ratio))
                o = F.saturation_o(full, t)[0]
                x = saturation_x(full, float(t), float(o[1]), float(o[2]))
                for name in ("saturation_t_from_spinodal", "saturation_t_from_ancillary"):
                    rows += [[name, code, t, i, o[i], x[i]] for i in range(3)]
    header = (
        f"# generator: gen_critical_point.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; scipy {scipy.__version__}\n"
        "# O 60 digits (formulas.critical_point, formulas.saturation_o); X scipy fsolve, float64\n"
        "function\tfluid\tt\tout\to\tx\n"
    )
    body = "".join(
        "\t".join(v if isinstance(v, str) else f"{float(v):.17g}" for v in row) + "\n"
        for row in rows
    )
    OUT.write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
