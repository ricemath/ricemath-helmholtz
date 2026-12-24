"""Reference for the propagation sum of src/uncertain.rs (mpmath, 50 digits).

For test functions f(x, y, z) it computes the exact partial derivatives g with mpmath and
the std_dev  sqrt(sum_ij g_i g_j u_i u_j r_ij)  for fixed inputs, standard deviations and
correlation tables. Output: tests/data/uncertain_reference.tsv. Run it from the repository
root:  python3 tools/oracle/uncertain_reference.py
Columns: name, g1 g2 g3, u1 u2 u3, r12 r13 r23, std_dev.
The derivatives of the fluid functions need a fluid record and are not in scope (see
docs/uncertainty-scope.md).
"""

import pathlib
from collections.abc import Callable
from typing import Any

import mpmath as mp

PRECISION = 50

FUNCS = {
    "product": lambda x, y, z: x * y * z,
    "ratio_square": lambda x, y, z: x * y**2 / z,
    "exp_log": lambda x, y, z: mp.exp(-x / y) * mp.log(z),
    "sqrt_sum": lambda x, y, z: mp.sqrt(x + y**2 + z**3),
}
POINTS = [
    (mp.mpf("1.5"), mp.mpf("2.25"), mp.mpf("3.75")),
    (mp.mpf("300"), mp.mpf("7.5"), mp.mpf("0.4")),
]
STDS = [
    (mp.mpf("0.1"), mp.mpf("0.2"), mp.mpf("0.05")),
    (0, mp.mpf("0.3"), 0),
    (0, 0, 0),
]
CORRS = [(0, 0, 0), (mp.mpf("0.5"), mp.mpf("-0.25"), mp.mpf("0.75")), (1, 1, 1)]


TERMS = [
    (mp.mpf("-4"), mp.mpf("1.5")),
    (mp.mpf("1.25"), mp.mpf("2.5")),
    (mp.mpf("0.75"), mp.mpf("1.75")),
]
T_CRIT = mp.mpf("250")
X_CRIT = mp.mpf("2000000")


def _s(t: mp.mpf) -> mp.mpf:
    theta = (T_CRIT - t) / T_CRIT
    return sum(n * theta**e for n, e in TERMS)


# The ancillary functions from spec/ancillary.yaml: theta = (t_crit - t) / t_crit.
ANCILLARY = {
    "ancillary_pressure": lambda t: X_CRIT * mp.exp(T_CRIT / t * _s(t)),
    "ancillary_liquid_density": lambda t: X_CRIT * (1 + _s(t)),
    "ancillary_vapor_density": lambda t: X_CRIT * mp.exp(_s(t)),
    "surface_tension": _s,
}
ANCILLARY_T = [mp.mpf("100"), mp.mpf("200"), mp.mpf("240.5")]
ANCILLARY_U = [mp.mpf("0.5"), mp.mpf("2")]


def ancillary_rows() -> list[str]:
    """Rows `anc`, function, t, std_dev, derivative, std_dev of the result (one input t).

    The `_dt` functions are the first derivative; their own slope is the second one.
    """
    rows = []
    for name, f in ANCILLARY.items():
        for order, suffix in ((1, ""), (2, "_dt")):
            for t in ANCILLARY_T:
                g = mp.diff(f, t, order)
                for u in ANCILLARY_U:
                    vals = [t, u, g, abs(g) * u]
                    rows.append(
                        "\t".join(["anc", name + suffix] + [str(mp.nstr(v, 30)) for v in vals])
                    )
    return rows


def _melting(ice: str) -> Callable[[Any], Any]:
    """Melting and sublimation pressure of IAPWS R14-08(2011), Eq. (1) to (6)."""
    tt, pt = mp.mpf("273.16"), mp.mpf("611.657")
    if ice == "Ih":
        a = [mp.mpf("1195393.37"), mp.mpf("80818.3159"), mp.mpf("3338.26860")]
        b = [mp.mpf(3), mp.mpf("25.75"), mp.mpf("103.75")]
        return lambda t: pt * (1 + sum(x * (1 - (t / tt) ** y) for x, y in zip(a, b, strict=True)))
    if ice == "III":
        return lambda t: (
            mp.mpf("208.566e6") * (1 - mp.mpf("0.299948") * (1 - (t / mp.mpf("251.165")) ** 60))
        )
    if ice == "V":
        return lambda t: (
            mp.mpf("350.1e6") * (1 - mp.mpf("1.18721") * (1 - (t / mp.mpf("256.164")) ** 8))
        )
    if ice == "VI":
        return lambda t: (
            mp.mpf("632.4e6")
            * (1 - mp.mpf("1.07476") * (1 - (t / mp.mpf("273.31")) ** mp.mpf("4.6")))
        )
    if ice == "VII":

        def f(t: mp.mpf) -> mp.mpf:
            th = t / 355
            return mp.mpf("2216e6") * mp.exp(
                mp.mpf("1.73683") * (1 - 1 / th)
                - mp.mpf("0.0544606") * (1 - th**5)
                + mp.mpf("8.06106e-8") * (1 - th**22)
            )

        return f
    a = [mp.mpf("-21.2144006"), mp.mpf("27.3203819"), mp.mpf("-6.1059813")]
    b = [mp.mpf("0.00333333333"), mp.mpf("1.20666667"), mp.mpf("1.70333333")]
    return lambda t: (
        pt * mp.exp(sum(x * (t / tt) ** y for x, y in zip(a, b, strict=True)) / (t / tt))
    )


MELTING_POINTS = {
    "Ih": ["255", "260", "270"],
    "III": ["252", "254", "256"],
    "V": ["258", "265", "273"],
    "VI": ["280", "300", "350"],
    "VII": ["360", "400", "700"],
    "sublimation": ["60", "150", "230"],
}


def water_rows() -> list[str]:
    """Rows `wat`, name, t, std_dev, derivative, std_dev of the result (one input t)."""
    rows = []
    for ice, ts in MELTING_POINTS.items():
        f = _melting(ice)
        name = "sublimation_pressure" if ice == "sublimation" else "melting_pressure_" + ice
        for t in map(mp.mpf, ts):
            g = mp.diff(f, t)
            for u in ANCILLARY_U:
                vals = [t, u, g, abs(g) * u]
                rows.append("\t".join(["wat", name] + [str(mp.nstr(v, 30)) for v in vals]))
    return rows


@mp.workdps(PRECISION + 5)
def main() -> None:
    """Write the reference table."""
    rows = ancillary_rows() + water_rows()
    for name, f in FUNCS.items():
        for p in POINTS:
            g = [mp.diff(f, p, tuple(1 if k == i else 0 for k in range(3))) for i in range(3)]
            for u in STDS:
                for c in CORRS:
                    r = [[1, c[0], c[1]], [c[0], 1, c[2]], [c[1], c[2], 1]]
                    if mp.det(mp.matrix(r)) < 0:
                        continue
                    var = sum(
                        g[i] * g[j] * u[i] * u[j] * r[i][j] for i in range(3) for j in range(3)
                    )
                    s = mp.sqrt(max(var, 0))
                    vals = g + list(u) + list(c) + [s]
                    rows.append("\t".join([name] + [str(mp.nstr(mp.mpf(v), 30)) for v in vals]))
    root = pathlib.Path(__file__).resolve().parents[2]
    (root / "tests" / "data" / "uncertain_reference.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
