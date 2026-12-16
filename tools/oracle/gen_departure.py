"""Generate departure-function references with mpmath (route O)."""

from __future__ import annotations

import importlib
import pathlib
import sys
from typing import Any

mp = importlib.import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
Number = Any
# All data are made up (no real fluid). Power terms (n, d, t, l, gamma); exponential-Gaussian
# terms (n, d, t, eta, epsilon, beta, gamma).
GENERALIZED = (
    [(0.5, 1, 0.25, 0, 0.0), (-0.25, 2, 1.5, 1, 1.0)],
    [(0.75, 2, 1.25, 1.0, 0.5, 0.25, 0.5)],
)
SPECIFIC = (
    [(-0.375, 3, 0.75, 0, 0.0)],
    [(0.25, 1, 2.5, 0.75, 0.25, 1.5, 0.5), (-0.5, 4, 1.0, 0.0, 0.0, 0.0, 0.0)],
)
# (F_ij, terms) in the pair order (0,1), (0,2), (1,2)
PAIRS = [(0.75, GENERALIZED), (-0.5, GENERALIZED), (1.0, SPECIFIC)]
CASES = {"binary": (0.25, 0.75), "ternary": (0.25, 0.375, 0.375), "pure": (1.0, 0.0)}
POINT = (0.5, 1.25)  # delta, tau
ORDERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)]


def binary(terms: tuple, delta: Number, tau: Number) -> Number:
    """alphar_ij of one pair."""
    power, gauss = terms
    total = mp.mpf(0)
    for n, d, t, e, g in power:
        total += n * delta**d * tau**t * (mp.exp(-g * delta**e) if e else 1)
    for n, d, t, eta, eps, beta, g in gauss:
        total += n * delta**d * tau**t * mp.exp(-eta * (delta - eps) ** 2 - beta * (delta - g))
    return total


def departure(x: list, delta: Number, tau: Number) -> Number:
    """Sum over i<j of x_i x_j F_ij alphar_ij."""
    pairs = [(i, j) for i in range(len(x)) for j in range(i + 1, len(x))]
    return sum(
        (
            x[i] * x[j] * f * binary(terms, delta, tau)
            for (i, j), (f, terms) in zip(pairs, PAIRS, strict=False)
        ),
        mp.mpf(0),
    )


def rows() -> list:
    """Values, delta and tau derivatives and independent-x derivatives."""
    out = []
    delta, tau = mp.mpf(POINT[0]), mp.mpf(POINT[1])
    for case, fractions in CASES.items():
        x = [mp.mpf(v) for v in fractions]
        for k, order in enumerate(ORDERS):
            value = mp.diff(lambda d, t, x=x: departure(x, d, t), (delta, tau), order)
            out.append(("departure", case, "alpha", k, value))
        for i in range(len(x)):
            slope = mp.diff(
                lambda y, i=i, x=x: departure([*x[:i], y, *x[i + 1 :]], delta, tau), x[i]
            )
            out.append(("departure", case, "dx", i, slope))
    x = [mp.mpf(v) for v in CASES["binary"]]

    def total(d: Number, t: Number, y: list) -> Number:
        """Add sum x_i alphar_i to the departure; both components have 0.5 delta tau^0.5."""
        return sum(y) * d * mp.sqrt(t) / 2 + departure(y, d, t)

    for k, order in enumerate(ORDERS):
        value = mp.diff(lambda d, t: total(d, t, x), (delta, tau), order)
        out.append(("mixture_alpha_departure", "binary", "residual", k, value))
    for i in range(len(x)):
        slope = mp.diff(lambda y, i=i: total(delta, tau, [*x[:i], y, *x[i + 1 :]]), x[i])
        out.append(("mixture_alpha_departure", "binary", "dar", i, slope))
    return out


@mp.workdps(60)
def main() -> None:
    """Write the reference table."""
    header = (
        f"# generator: gen_departure.py 1.0; date {sys.argv[1]}; python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}\n"
        "# form of Kunz and Wagner 2012 (GERG-2008) as recalled, not read; O 60 digits, mp.diff; "
        "made-up data\n"
        "function\tcase\tout\tindex\to\n"
    )
    body = "".join(
        f"{f}\t{case}\t{name}\t{i}\t{float(v):.17g}\n" for f, case, name, i, v in rows()
    )
    path = HERE.parent.parent / "tests" / "data" / "departure.tsv"
    path.write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
