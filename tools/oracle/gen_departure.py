"""Generate departure function references with mpmath (route O) from synthetic data."""

from __future__ import annotations

import sys
from typing import TYPE_CHECKING, Any

import gen_mixture as base

if TYPE_CHECKING:
    from collections.abc import Callable

mp = base.mp
Number = Any
# All coefficients are synthetic (made up) and exact in binary32.
# Power terms (n, d, t, l, gamma) and GERG terms (n, d, t, eta, epsilon, beta, gamma).
SHARED = (((0.5, 1, 0.5, 0, 0.0), (-0.25, 2, 1.5, 1, 1.0)),
          ((0.375, 2, 1.25, 1.0, 0.5, 0.75, 0.5),))
SPECIFIC = (((-0.125, 3, 0.75, 0, 0.0),),
            ((0.625, 1, 2.0, 0.5, 0.25, 0.25, 0.75), (-0.5, 3, 1.0, 1.25, 0.5, 0.5, 0.25)))
# (F_ij, function): two pairs share one generalized function, one pair has its own.
PAIRS = {(0, 1): (0.75, SHARED), (0, 2): (1.25, SHARED), (1, 2): (1.0, SPECIFIC)}
POINTS = {"a": (0.5, 1.25), "b": (1.25, 0.875)}  # (delta, tau)


def function(terms: tuple, delta: Number, tau: Number) -> Number:
    """alphar_ij of one pair."""
    power, gerg = terms
    total = mp.mpf(0)
    for n, d, t, ell, g in power:
        damping = mp.exp(-g * delta**ell) if ell else 1
        total += n * delta**d * tau**t * damping
    for n, d, t, eta, eps, beta, g in gerg:
        total += n * delta**d * tau**t * mp.exp(-eta * (delta - eps) ** 2 - beta * (delta - g))
    return total


def departure(x: list, delta: Number, tau: Number) -> Number:
    """Sum over i < j of x_i x_j F_ij alphar_ij."""
    total = mp.mpf(0)
    for (i, j), (f, terms) in PAIRS.items():
        if j < len(x):
            total += x[i] * x[j] * f * function(terms, delta, tau)
    return total


def residual(x: list, delta: Number, tau: Number) -> Number:
    """Residual part of the mixture with departure."""
    pure = sum(xi * base.residual(i, delta, tau) for i, xi in enumerate(x))
    return pure + departure(x, delta, tau)


def rows_of(key: tuple, f: Callable[..., Number], x: list, point: tuple) -> list:
    """Value, delta and tau derivatives and composition derivatives of f."""
    name, case = key
    delta, tau = point
    rows = [
        (name, case, "d", k, mp.diff(lambda d, t: f(x, d, t), point, order))
        for k, order in enumerate(base.ORDERS)
    ]
    for i in range(len(x)):

        def along(y: Number, i: int = i) -> Number:
            return f([*x[:i], y, *x[i + 1 :]], delta, tau)

        rows.append((name, case, "dx", i, mp.diff(along, x[i])))
    return rows


@mp.workdps(60)
def main() -> None:
    """Write the reference table."""
    print(
        f"# generator: gen_departure.py 1.0; date {sys.argv[1]}; python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}"
    )
    print("# synthetic (made-up) coefficients, F_ij and states; O 60 digits, mp.diff")
    print("function\tcase\tout\tindex\tvalue")
    rows = []
    for point, (d, t) in POINTS.items():
        for case, fractions in base.CASES.items():
            x = [mp.mpf(v) for v in fractions]
            delta, tau = mp.mpf(d), mp.mpf(t)
            rows += rows_of(("departure", f"{case}_{point}"), departure, x, (delta, tau))
    delta, tau = (mp.mpf(v) for v in base.POINT[:2])
    for case, fractions in base.CASES.items():
        x = [mp.mpf(v) for v in fractions]
        rows += rows_of(("mixture_alpha_departure", case), residual, x, (delta, tau))
    for name, case, out, index, value in rows:
        print(f"{name}\t{case}\t{out}\t{index}\t{mp.nstr(value, 17, strip_zeros=True)}")


if __name__ == "__main__":
    main()
