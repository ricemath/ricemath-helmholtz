"""Route X: plain textbook forms in numpy float64 and scipy root finders.

No independent Helmholtz package is installed in the oracle environment (CoolProp and
`thermo` are not), so route X is a coarse check of the same mathematics: the textbook forms of
the derivatives (not the expanded forms of the crate), `numpy` float64 arithmetic, and the
scipy root finders `brentq` and `fsolve` for the solvers. The generator drops a route X value
that differs from route O by more than 1e-9 of the row scale.
"""

from __future__ import annotations

import math

import numpy as np
from scipy import optimize


def _f(x: object) -> float:
    return float(x)


def alpha0(ideal: dict, dl: float, tau: float) -> list:
    """Return the textbook ideal part: ln(1 - exp(-x)) and exp(x) forms."""
    a = math.log(dl) + _f(ideal["a1"]) + _f(ideal["a2"]) * tau + _f(ideal["c"]) * math.log(tau)
    a_t = _f(ideal["a2"]) + _f(ideal["c"]) / tau
    a_tt = -_f(ideal["c"]) / tau**2
    for n_raw, t_raw in ideal["power"]:
        n, t = _f(n_raw), _f(t_raw)
        a += n * tau**t
        a_t += n * t * tau ** (t - 1)
        a_tt += n * t * (t - 1) * tau ** (t - 2)
    for v_raw, th_raw in ideal["planck"]:
        v, th = _f(v_raw), _f(th_raw)
        x = th * tau
        with np.errstate(over="ignore", invalid="ignore", divide="ignore"):
            e = np.exp(np.float64(x))
            a += v * np.log(1 - np.exp(-x))
            a_t += v * th / (e - 1)
            a_tt -= v * th * th * e / (e - 1) ** 2
    return [a, 1 / dl, a_t, -1 / dl**2, 0.0, a_tt]


def _term(kind: str, term: tuple, dl: float, tau: float) -> list:
    """Return the textbook derivative forms of one term (they divide by delta)."""
    if kind == "power":
        n, d, t, lam, g = term
        n, t, g = _f(n), _f(t), _f(g)
        lg = lam * g * dl**lam if lam else 0.0
        f = n * dl**d * tau**t * (math.exp(-g * dl**lam) if lam else 1.0)
        fd = f * (d - lg) / dl
        fdd = f * ((d - lg) * (d - 1 - lg) - lam * lg) / dl**2
        ft = t / tau
        return [f, fd, f * ft, fdd, fd * ft, f * t * (t - 1) / tau**2]
    if kind == "gauss":
        n, d, t, eta, beta, gamma, eps = (_f(x) for x in term)
        f = n * dl**d * tau**t * math.exp(-eta * (dl - eps) ** 2 - beta * (tau - gamma) ** 2)
        gd = d / dl - 2 * eta * (dl - eps)
        gt = t / tau - 2 * beta * (tau - gamma)
        return [
            f,
            f * gd,
            f * gt,
            f * (gd**2 - d / dl**2 - 2 * eta),
            f * gd * gt,
            f * (gt**2 - t / tau**2 - 2 * beta),
        ]
    n, a, b, beta, aa, bb, cc, dd = (_f(x) for x in term)
    u = np.float64((dl - 1) ** 2)
    th = (1 - tau) + aa * u ** (1 / (2 * beta))
    big = th**2 + bb * u**a
    if big == 0:
        return [math.nan] * 6
    psi = math.exp(-cc * u - dd * (tau - 1) ** 2)
    with np.errstate(divide="ignore", invalid="ignore"):
        q = np.float64(dl - 1)
        dd_ = q * (aa * th * 2 / beta * u ** (1 / (2 * beta) - 1) + 2 * bb * a * u ** (a - 1))
        ddd = dd_ / q + q**2 * (
            4 * bb * a * (a - 1) * u ** (a - 2)
            + 2 * aa**2 / beta**2 * (u ** (1 / (2 * beta) - 1)) ** 2
            + aa * th * 4 / beta * (1 / (2 * beta) - 1) * u ** (1 / (2 * beta) - 2)
        )
    bd = b * big ** (b - 1) * dd_
    bdd = b * (big ** (b - 1) * ddd + (b - 1) * big ** (b - 2) * dd_**2)
    bt = -2 * th * b * big ** (b - 1)
    btt = 2 * b * big ** (b - 1) + 4 * th**2 * b * (b - 1) * big ** (b - 2)
    bdt = (
        -aa * b * 2 / beta * big ** (b - 1) * q * u ** (1 / (2 * beta) - 1)
        - 2 * th * b * (b - 1) * big ** (b - 2) * dd_
    )
    pd = -2 * cc * (dl - 1) * psi
    pdd = (2 * cc * u - 1) * 2 * cc * psi
    pt = -2 * dd * (tau - 1) * psi
    ptt = (2 * dd * (tau - 1) ** 2 - 1) * 2 * dd * psi
    pdt = 4 * cc * dd * (dl - 1) * (tau - 1) * psi
    db = big**b
    return [
        n * db * dl * psi,
        n * (db * (psi + dl * pd) + bd * dl * psi),
        n * dl * (bt * psi + db * pt),
        n * (db * (2 * pd + dl * pdd) + 2 * bd * (psi + dl * pd) + bdd * dl * psi),
        n * (db * (pt + dl * pdt) + dl * bd * pt + bt * (psi + dl * pd) + bdt * dl * psi),
        n * dl * (btt * psi + 2 * bt * pt + db * ptt),
    ]


def terms(kind: str, ts: list, dl: float, tau: float) -> list:
    """Return a term set in float64 (NaN where a textbook form divides by 0)."""
    s = [0.0] * 6
    with np.errstate(all="ignore"):
        for term in ts:
            s = [x + y for x, y in zip(s, _term(kind, term, dl, tau), strict=True)]
    return [float(v) for v in s]


def alphar(fl: dict, dl: float, tau: float) -> list:
    """Return the residual part in float64."""
    s = [0.0] * 6
    for kind in ("power", "gauss", "nonanalytic"):
        s = [x + y for x, y in zip(s, terms(kind, fl[kind], dl, tau), strict=True)]
    return s


def state(fl: dict, t: float, rho: float) -> list:
    """Return the textbook property formulas in float64."""
    dl, tau = rho / _f(fl["rho_red"]), _f(fl["t_red"]) / t
    i, r = alpha0(fl["ideal"], dl, tau), alphar(fl, dl, tau)
    big_r = _f(fl["r"])
    rt = big_r * t
    z = 1 + dl * r[1]
    dpr = 1 + 2 * dl * r[1] + dl**2 * r[3]
    y = 1 + dl * r[1] - dl * tau * r[4]
    cv = -big_r * tau**2 * (i[5] + r[5])
    w2 = rt / _f(fl["molar_mass"]) * (dpr + y**2 * big_r / cv)
    return [
        rho * rt * z,
        z,
        rt * tau * (i[2] + r[2]),
        rt * (1 + tau * (i[2] + r[2]) + dl * r[1]),
        big_r * (tau * (i[2] + r[2]) - i[0] - r[0]),
        rt * (i[0] + r[0]),
        rt * (1 + i[0] + r[0] + dl * r[1]),
        cv,
        cv + big_r * y**2 / dpr,
        math.sqrt(w2) if w2 > 0 else math.nan,
        rt * dpr,
        rho * big_r * y,
        r[0] + dl * r[1] - math.log(z) if z > 0 else math.nan,
    ]


def pressure(fl: dict, t: float, rho: float) -> float:
    """p(T, rho) in float64."""
    dl = rho / _f(fl["rho_red"])
    return rho * _f(fl["r"]) * t * (1 + dl * alphar(fl, dl, _f(fl["t_red"]) / t)[1])


def density(fl: dict, p: float, t: float, rho_o: float) -> float:
    """Brentq on p(rho) - p in a bracket of 1e-6 around the oracle root."""
    return optimize.brentq(
        lambda r: pressure(fl, t, r) - p,
        rho_o * (1 - 1e-6),
        rho_o * (1 + 1e-6),
        xtol=1e-300,
        rtol=8.9e-16,
    )


def _g(fl: dict, t: float, rho: float) -> float:
    dl, tau = rho / _f(fl["rho_red"]), _f(fl["t_red"]) / t
    r = alphar(fl, dl, tau)
    return r[0] + dl * r[1] + math.log(dl)


def saturation_t(fl: dict, t: float, rl0: float, rv0: float) -> list:
    """Fsolve on equal pressure and equal Gibbs energy."""

    def eqs(x: list) -> list:
        return [
            pressure(fl, t, x[0]) / pressure(fl, t, x[1]) - 1,
            _g(fl, t, x[0]) - _g(fl, t, x[1]),
        ]

    rl, rv = optimize.fsolve(eqs, [rl0, rv0], xtol=1e-15)
    return [pressure(fl, t, rv), rl, rv]


def saturation_p(fl: dict, p: float, t0: float, rl0: float, rv0: float) -> list:
    """Fsolve on the three saturation equations at p."""

    def eqs(x: list) -> list:
        return [
            pressure(fl, x[0], x[1]) / p - 1,
            pressure(fl, x[0], x[2]) / p - 1,
            _g(fl, x[0], x[1]) - _g(fl, x[0], x[2]),
        ]

    return list(optimize.fsolve(eqs, [t0, rl0, rv0], xtol=1e-15))


def ancillary(kind: int, ts: list, t_crit: float, x_crit: float, t: float) -> float:
    """Return the ancillary forms with theta = 1 - T / Tc."""
    th = 1 - t / t_crit
    s = sum(_f(n) * th ** _f(e) for n, e in ts)
    if kind == 0:
        return x_crit * math.exp(t_crit / t * s)
    if kind == 1:
        return x_crit * (1 + s)
    return x_crit * math.exp(s)


def virial(fl: dict, t: float) -> list:
    """B and C from the textbook forms at a small delta (1e-12): a coarse limit."""
    rr = _f(fl["rho_red"])
    r = alphar(fl, 1e-12, _f(fl["t_red"]) / t)
    return [r[1] / rr, r[3] / rr**2]


def boyle(fl: dict, t_lo: float, t_hi: float) -> float:
    """Brentq on B(T)."""
    return optimize.brentq(lambda t: virial(fl, t)[0], t_lo, t_hi, xtol=1e-300, rtol=8.9e-16)
