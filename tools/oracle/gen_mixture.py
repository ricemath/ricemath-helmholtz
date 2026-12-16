"""Generate mixture reducing and mixture Helmholtz references with mpmath (route O)."""

from __future__ import annotations

import importlib
import pathlib
import sys
from typing import Any

mp = importlib.import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
Number = Any
# All data are made up (no real fluid); fractions are exact in binary32.
CRITICAL = [(200, 8000), (300, 5000), (400, 3000)]  # (T_c, rho_c)
GERG = {(0, 1): (1.25, 0.875, 0.75, 1.125), (0, 2): (0.875, 1.25, 1.5, 0.75),
        (1, 2): (1.0625, 0.9375, 0.9375, 1.0625)}  # (beta_t, gamma_t, beta_v, gamma_v)
LJ = {(0, 1): (-12.5, 2**-16), (0, 2): (8.0, -(2**-17)), (1, 2): (4.0, 2**-18)}
IDEAL = [(0.5, -0.25, 2.5, (0.75, -0.5), (1.5, 2.0)), (-1.0, 0.5, 3.0, (-0.25, 1.5), (0.5, 1.0)),
         (0.25, 1.0, 3.5, (0.125, 2.0), (2.0, 0.5))]  # (a1, a2, c, (n, t), (v, theta))
RESIDUAL = [(0.5, -1.25), (-0.75, -0.5), (0.25, -1.75)]  # (n of term 1, n of term 2)
CASES = {"binary": (0.25, 0.75), "ternary": (0.25, 0.375, 0.375), "pure": (1.0, 0.0)}
POINT = (0.5, 1.25, 320, 5120)  # delta, tau, T_r, rho_r
ORDERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)]
# Departure terms: power (n, d, t, l); exponential-Gaussian (n, d, t, eta, epsilon, beta, gamma).
SHARED = ([(0.5, 1, 0.25, 0), (-0.25, 2, 1.5, 1)], [(0.75, 2, 1.25, 1.0, 0.5, 0.25, 0.5)])
OWN = ([(-0.375, 3, 0.75, 0)],
       [(0.25, 1, 2.5, 0.75, 0.25, 1.5, 0.5), (-0.5, 4, 1.0, 0.0, 0.0, 0.0, 0.0)])
PAIRS = {(0, 1): (0.75, SHARED), (0, 2): (-0.5, SHARED), (1, 2): (1.0, OWN)}  # F_ij, terms


def reducing(method: str, x: list) -> tuple:
    """T_r and rho_r of the published formula."""
    t, v = mp.mpf(0), mp.mpf(0)
    for i, xi in enumerate(x):
        tc, rc = CRITICAL[i]
        weight = xi**2 if method == "gerg" else xi
        t += weight * tc
        v += weight / mp.mpf(rc)
        for j in range(i + 1, len(x)):
            xj, (tcj, rcj) = x[j], CRITICAL[j]
            if method == "lj":
                t += xi * xj * LJ[i, j][0]
                v += xi * xj * LJ[i, j][1]
            elif xi or xj:
                bt, gt, bv, gv = (mp.mpf(p) for p in GERG[i, j])
                pre = 2 * xi * xj * (xi + xj)
                vij = (mp.cbrt(mp.mpf(1) / rc) + mp.cbrt(mp.mpf(1) / rcj)) ** 3 / 8
                t += pre / (bt**2 * xi + xj) * bt * gt * mp.sqrt(tc * tcj)
                v += pre / (bv**2 * xi + xj) * bv * gv * vij
    return t, 1 / v


def ideal(i: int, delta: Number, tau: Number) -> Number:
    """alpha0 of component i at mixture (delta, tau)."""
    a1, a2, c, (n, t), (vv, theta) = IDEAL[i]
    tc, rc = CRITICAL[i]
    d = delta * POINT[3] / mp.mpf(rc)
    u = tau * tc / mp.mpf(POINT[2])
    return mp.log(d) + a1 + a2 * u + c * mp.log(u) + n * u**t + vv * mp.log(1 - mp.exp(-theta * u))


def residual(i: int, delta: Number, tau: Number) -> Number:
    """Residual part of component i."""
    n1, n2 = RESIDUAL[i]
    return n1 * delta * tau**0.5 + n2 * delta**2 * tau**1.5 * mp.exp(-delta)


def reducing_rows() -> list:
    """Values and independent-x derivatives of both reducing methods."""
    rows = []
    for method in ("gerg", "lj"):
        for case, fractions in CASES.items():
            x = [mp.mpf(v) for v in fractions]
            values = reducing(method, x)
            for k, name in enumerate(("t_r", "rho_r")):
                rows.append((f"reducing_{method}", case, name, 0, values[k]))
                for i in range(len(x)):

                    def along(
                        y: Number, i: int = i, k: int = k, x: list = x, m: str = method
                    ) -> Number:
                        return reducing(m, [*x[:i], y, *x[i + 1 :]])[k]

                    # one-sided step at a zero fraction, to stay inside the domain
                    slope = mp.diff(along, x[i], direction=0 if x[i] else 1)
                    rows.append((f"reducing_{method}", case, f"d{name}", i, slope))
    return rows


def alpha_rows() -> list:
    """Ideal and residual parts, their derivatives and the composition derivatives."""
    rows = []
    delta, tau = mp.mpf(POINT[0]), mp.mpf(POINT[1])
    for case, fractions in CASES.items():
        x = [mp.mpf(v) for v in fractions]
        parts = {
            "ideal": lambda d, t, x=x: sum(
                xi * (ideal(i, d, t) + mp.log(xi)) for i, xi in enumerate(x) if xi
            ),
            "residual": lambda d, t, x=x: sum(xi * residual(i, d, t) for i, xi in enumerate(x)),
        }
        for name, f in parts.items():
            for out, order in enumerate(ORDERS):
                rows.append(("mixture_alpha", case, name, out, mp.diff(f, (delta, tau), order)))
        for i, xi in enumerate(x):
            if xi:
                slope = mp.diff(lambda y, i=i: y * (ideal(i, delta, tau) + mp.log(y)), xi)
                rows.append(("mixture_alpha", case, "da0", i, slope))
            rows.append(("mixture_alpha", case, "dar", i, residual(i, delta, tau)))
    return rows


def departure(x: list, delta: Number, tau: Number) -> Number:
    """Sum over i<j of x_i x_j F_ij alphar_ij."""
    total = mp.mpf(0)
    for (i, j), (f, (power, gauss)) in PAIRS.items():
        if j >= len(x):
            continue
        a = sum(n * delta**d * tau**t * (mp.exp(-(delta**e)) if e else 1) for n, d, t, e in power)
        for n, d, t, eta, eps, beta, g in gauss:
            a += n * delta**d * tau**t * mp.exp(-eta * (delta - eps) ** 2 - beta * (delta - g))
        total += x[i] * x[j] * f * a
    return total


def departure_rows() -> list:
    """Give the departure alone and added to the residual part, with all derivatives."""
    rows = []
    delta, tau = mp.mpf(POINT[0]), mp.mpf(POINT[1])
    for case, fractions in CASES.items():
        x = [mp.mpf(v) for v in fractions]

        def total(y: list, d: Number, t: Number) -> Number:
            return departure(y, d, t) + sum(yi * residual(i, d, t) for i, yi in enumerate(y))

        for function, name, slope_name, f in (
            ("departure", "alpha", "dx", departure),
            ("mixture_alpha_departure", "residual", "dar", total),
        ):
            for out, order in enumerate(ORDERS):
                value = mp.diff(lambda d, t, x=x, f=f: f(x, d, t), (delta, tau), order)
                rows.append((function, case, name, out, value))
            for i in range(len(x)):
                slope = mp.diff(
                    lambda v, i=i, x=x, f=f: f([*x[:i], v, *x[i + 1 :]], delta, tau), x[i]
                )
                rows.append((function, case, slope_name, i, slope))
    return rows


@mp.workdps(60)
def main() -> None:
    """Write the reference table."""
    header = (
        f"# generator: gen_mixture.py 1.0; date {sys.argv[1]}; python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}\n"
        "# formulas as recalled, not read: Kunz and Wagner 2012 (GERG-2008); Lemmon and "
        "Jacobsen 1999/2004; O 60 digits, mp.diff; made-up data\n"
        "function\tcase\tout\tindex\to\n"
    )
    body = "".join(
        f"{f}\t{case}\t{out}\t{i}\t{float(v):.17g}\n"
        for f, case, out, i, v in reducing_rows() + alpha_rows() + departure_rows()
    )
    path = HERE.parent.parent / "tests" / "data" / "mixture.tsv"
    path.write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
