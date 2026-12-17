"""Generate departure function references with mpmath (route O) from synthetic data."""

from __future__ import annotations

import sys
from typing import Any

import formulas
import gen_mixture as base

mp = base.mp
Number = Any
# Synthetic (made up): power terms (n, d, t, l, gamma), GERG (n, d, t, eta, epsilon, beta, gamma).
SHARED = (((0.5, 1, 0.5, 0, 0.0), (-0.25, 2, 1.5, 1, 1.0)),
          ((0.375, 2, 1.25, 1.0, 0.5, 0.75, 0.5),))
SPECIFIC = (((-0.125, 3, 0.75, 0, 0.0),),
            ((0.625, 1, 2.0, 0.5, 0.25, 0.25, 0.75), (-0.5, 3, 1.0, 1.25, 0.5, 0.5, 0.25)))
PAIRS = {(0, 1): (0.75, SHARED), (0, 2): (1.25, SHARED), (1, 2): (1.0, SPECIFIC)}  # (F_ij, terms)


def departure(x: list, delta: Number, tau: Number) -> Number:
    """Sum over i < j of x_i x_j F_ij alphar_ij."""
    total = mp.mpf(0)
    for (i, j), (f, (power, gerg)) in PAIRS.items():
        if j < len(x):
            part = sum(formulas.power_term_o(term, delta, tau)[0] for term in power)
            for n, d, t, eta, eps, beta, g in gerg:
                bell = mp.exp(-eta * (delta - eps) ** 2 - beta * (delta - g))
                part += n * delta**d * tau**t * bell
            total += x[i] * x[j] * f * part
    return total


def mixed(x: list, delta: Number, tau: Number) -> Number:
    """Residual part of the mixture with departure."""
    pure = sum(xi * base.residual(i, delta, tau) for i, xi in enumerate(x))
    return pure + departure(x, delta, tau)


@mp.workdps(60)
def main() -> None:
    """Write the reference table."""
    print(f"# generator: gen_departure.py 1.0; date {sys.argv[1]}; mpmath {mp.__version__}")
    print("# synthetic (made-up) coefficients, F_ij and states; O 60 digits, mp.diff")
    print("function\tcase\tout\tindex\tvalue")
    for name, f, point in (("departure", departure, (1.25, 0.875)),
                           ("mixture_alpha_departure", mixed, base.POINT[:2])):
        delta, tau = (mp.mpf(v) for v in point)
        for case, fractions in base.CASES.items():
            x = [mp.mpf(v) for v in fractions]
            rows = [("d", k, mp.diff(lambda d, t, f=f, x=x: f(x, d, t), (delta, tau), order))
                    for k, order in enumerate(base.ORDERS)]
            for i, xi in enumerate(x):

                def along(
                    y: Number, i: int = i, f: Any = f, x: list = x, at: tuple = (delta, tau)
                ) -> Number:
                    return f([*x[:i], y, *x[i + 1 :]], *at)

                rows.append(("dx", i, mp.diff(along, xi)))
            for out, index, value in rows:
                print(f"{name}\t{case}\t{out}\t{index}\t{mp.nstr(value, 17, strip_zeros=True)}")


if __name__ == "__main__":
    main()
