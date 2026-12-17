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


def value(delta: Number, tau: Number, *x: Number, pure: int) -> Number:
    """Departure sum over i < j; with `pure` = 1 plus the residual parts of the components."""
    total = pure * sum(xi * base.residual(i, delta, tau) for i, xi in enumerate(x))
    for (i, j), (f, (power, gerg)) in PAIRS.items():
        if j < len(x):
            part = sum(formulas.power_term_o(term, delta, tau)[0] for term in power)
            for n, d, t, eta, eps, beta, g in gerg:
                bell = mp.exp(-eta * (delta - eps) ** 2 - beta * (delta - g))
                part += n * delta**d * tau**t * bell
            total += x[i] * x[j] * f * part
    return total


@mp.workdps(60)
def main() -> None:
    """Write the reference table."""
    print(f"# gen_departure.py 1.0; {sys.argv[1]}; mpmath {mp.__version__}; synthetic data")
    print("function\tcase\ta a_d a_t a_dd a_dt a_tt dx...")
    for name, pure, point in (("departure", 0, (1.25, 0.875)),
                              ("mixture_alpha_departure", 1, base.POINT[:2])):
        for case, x in base.CASES.items():
            at = [mp.mpf(v) for v in (*point, *x)]

            def f(*v: Number, pure: int = pure) -> Number:
                return value(*v, pure=pure)

            orders = [*base.ORDERS, *((0, 0, *(int(i == k) for i in range(len(x))))
                                      for k in range(len(x)))]
            values = [mp.diff(f, at, o + (0,) * (len(at) - len(o))) for o in orders]
            print(name, case, *(mp.nstr(v, 17, strip_zeros=True) for v in values), sep="\t")


if __name__ == "__main__":
    main()
