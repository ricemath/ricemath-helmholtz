"""The oracle of the fixtures: the made-up test data and the routes O and S (mpmath).

Route O evaluates the formulas of the method (the closed-form derivatives of each term kind,
the property formulas, the defining equations of the solvers) at 60 digits. Route S is an
independent computation at 110 digits: `mpmath.diff` of the value-only Helmholtz functions
(no derivative formula is shared with route O), and for the solvers the residual of the
defining equations evaluated with route S derivatives. Nothing here calls the crate.

All coefficient sets are made-up test inputs (they belong to no real fluid). Each value is
rounded to float32 by `f32` before use, so the same input is exact in both fixture files.
"""

from __future__ import annotations

import math
from itertools import pairwise

import mpmath as mp
import numpy as np
from mirror import Mirror

SCAN = Mirror(np.float64)

DPS_O = 60
DPS_S = 110

# ---------------------------------------------------------------------------------------------
# Made-up coefficient sets (decimal strings; rounded to float32 by `f32`).

IDEAL = {
    1: {
        "a1": "-3.0",
        "a2": "4.5",
        "c": "2.5",
        "power": [],
        "planck": [("1.2", "1.8"), ("0.6", "4.7")],
    },
    2: {
        "a1": "1.0",
        "a2": "-2.0",
        "c": "3.0",
        "power": [("0.02", "-1.0"), ("-0.003", "-2.0"), ("0.01", "1.5")],
        "planck": [("0.8", "0.25"), ("1.5", "3.0")],
    },
    3: {"a1": "0.0", "a2": "0.0", "c": "1.5", "power": [], "planck": [("2.0", "40.0")]},
}

# PowerTerm: (n, d, t, l, gamma); l = 0 is a polynomial term (gamma is not used).
POLY = [
    ("0.35", 1, "0.25", 0, "0"),
    ("-1.73", 1, "1.5", 0, "0"),
    ("0.48", 2, "1.0", 0, "0"),
    ("-0.0993", 3, "0.0", 0, "0"),
    ("0.001", 8, "0.0", 0, "0"),
]
EXPO = [
    ("-0.04", 2, "2.0", 1, "1.0"),
    ("0.015", 3, "3.0", 2, "1.0"),
    ("-0.002", 1, "4.0", 3, "1.3"),
]
POWER = {
    1: POLY,
    2: POLY + EXPO,
    3: [
        ("0.001", 12, "0.25", 4, "2.0"),
        ("-5.0", 1, "0.5", 1, "1.0"),
        ("2.5", 4, "-1.5", 2, "0.5"),
    ],
}
# GaussTerm fields are n, d, t, eta, beta, gamma, epsilon
GAUSS = {
    1: [
        ("0.05", 1, "1.0", "20.0", "150.0", "1.2", "1.0"),
        ("-0.02", 2, "2.5", "1.0", "1.5", "1.1", "0.8"),
    ],
    2: [("0.3", 3, "0.0", "0.5", "0.0", "1.0", "2.0")],
}
# NonAnalyticTerm fields: n, a, b, beta, big_a, big_b, big_c, big_d
NONANALYTIC = {
    1: [("-0.01", "3.5", "0.9", "0.3", "0.3", "0.2", "30.0", "600.0")],
    2: [("0.005", "3.0", "0.95", "0.5", "0.25", "0.3", "25.0", "300.0")],
}
# Fluids: reducing values, gas constant, molar mass, the largest density, and the sets.
# The critical point of each fluid is computed (`critical_point`), not typed.
FLUID = {
    1: {
        "t_red": "400.0",
        "rho_red": "5000.0",
        "r": "8.314462618",
        "molar_mass": "0.05",
        "rho_max": "30000.0",
        "ideal": 1,
        "power": 2,
        "gauss": 0,
        "nonanalytic": 0,
    },
    2: {
        "t_red": "400.0",
        "rho_red": "5000.0",
        "r": "8.314462618",
        "molar_mass": "0.05",
        "rho_max": "30000.0",
        "ideal": 2,
        "power": 2,
        "gauss": 1,
        "nonanalytic": 1,
    },
}
# AncillaryTerm: (n, t), t > 0
ANCILLARY = {
    1: [("-6.0", "1.0"), ("1.5", "1.5"), ("-1.2", "2.5"), ("-3.0", "5.0")],
    2: [("1.8", "0.35"), ("0.8", "0.8"), ("-0.3", "2.0")],
    3: [("-2.5", "0.38"), ("-6.0", "1.2"), ("-15.0", "3.0")],
}


def f32(x: object) -> mp.mpf:
    """Return the float32 value nearest to `x` as an exact mpf."""
    return mp.mpf(float(np.float32(float(mp.mpf(x)))))


def ideal_set(code: int) -> dict:
    """Return the ideal set `code` with float32-exact values."""
    s = IDEAL[code]
    return {
        "a1": f32(s["a1"]),
        "a2": f32(s["a2"]),
        "c": f32(s["c"]),
        "power": [(f32(n), f32(t)) for n, t in s["power"]],
        "planck": [(f32(v), f32(th)) for v, th in s["planck"]],
    }


def power_set(code: int) -> list:
    """Return the power set `code` (n, d, t, l, gamma)."""
    return [(f32(n), d, f32(t), lam, f32(g)) for n, d, t, lam, g in POWER[code]]


def gauss_set(code: int) -> list:
    """Return the Gaussian set `code` (n, d, t, eta, beta, gamma, epsilon); code 0 is empty."""
    if code == 0:
        return []
    return [(f32(n), d, *(f32(v) for v in rest)) for n, d, *rest in GAUSS[code]]


def nonanalytic_set(code: int) -> list:
    """Return the non-analytic set `code` (n, a, b, beta, A, B, C, D); code 0 is empty."""
    if code == 0:
        return []
    return [tuple(f32(v) for v in term) for term in NONANALYTIC[code]]


def ancillary_set(code: int) -> list:
    """Return the ancillary set `code` (n, t)."""
    return [(f32(n), f32(t)) for n, t in ANCILLARY[code]]


def fluid(code: int, crit: dict | None = None) -> dict:
    """Return the fluid `code`: float32-exact values, the sets, and the critical point if given."""
    s = FLUID[code]
    out = {k: f32(s[k]) for k in ("t_red", "rho_red", "r", "molar_mass", "rho_max")}
    out["ideal"] = ideal_set(s["ideal"])
    out["power"] = power_set(s["power"])
    out["gauss"] = gauss_set(s["gauss"])
    out["nonanalytic"] = nonanalytic_set(s["nonanalytic"])
    if crit is not None:
        out.update(crit)
    return out


# ---------------------------------------------------------------------------------------------
# Route O: the derivative formulas. Each function returns (values, scales): six values in the
# order a, a_d, a_t, a_dd, a_dt, a_tt, and the sum of the absolute contributions of each.

OUTS = 6


def _acc(vals: list, scales: list, parts: list) -> None:
    for i, p in enumerate(parts):
        vals[i] += p
        scales[i] += abs(p)


def alpha0_o(ideal: dict, dl: mp.mpf, tau: mp.mpf) -> tuple[list, list]:
    """Return the ideal part and its derivatives."""
    v = [mp.mpf(0)] * OUTS
    s = [mp.mpf(0)] * OUTS
    _acc(v, s, [mp.log(dl), 1 / dl, 0, -1 / dl**2, 0, 0])
    _acc(v, s, [ideal["a1"], 0, 0, 0, 0, 0])
    _acc(v, s, [ideal["a2"] * tau, 0, ideal["a2"], 0, 0, 0])
    c = ideal["c"]
    _acc(v, s, [c * mp.log(tau), 0, c / tau, 0, 0, -c / tau**2])
    for n, t in ideal["power"]:
        p = n * mp.power(tau, t)
        _acc(v, s, [p, 0, t * p / tau, 0, 0, t * (t - 1) * p / tau**2])
    for vv, th in ideal["planck"]:
        x = th * tau
        e = mp.exp(x)
        _acc(
            v,
            s,
            [vv * mp.log(1 - 1 / e), 0, vv * th / (e - 1), 0, 0, -vv * th**2 * e / (e - 1) ** 2],
        )
    return v, s


def power_term_o(term: tuple, dl: mp.mpf, tau: mp.mpf) -> list:
    """One power term (closed-form derivatives in the expanded form valid at delta = 0)."""
    n, d, t, lam, g = term
    if lam == 0:
        gg, h, e = mp.mpf(0), mp.mpf(0), mp.mpf(1)
    else:
        dll = g * dl**lam
        gg, h, e = lam * dll, lam * g * mp.power(dl, lam - 1), mp.exp(-dll)
    c = n * mp.power(tau, t) * e
    dd = mp.power(dl, d)
    dd1 = mp.power(dl, d - 1)
    a = c * dd
    a_d = c * (d * dd1 - dd * h)
    a_dd = c * (
        (d * (d - 1) * mp.power(dl, d - 2) if d >= 2 else 0) + dd1 * h * (gg - 2 * d + 1 - lam)
    )
    return [a, a_d, t * a / tau, a_dd, t * a_d / tau, t * (t - 1) * a / tau**2]


def gauss_term_o(term: tuple, dl: mp.mpf, tau: mp.mpf) -> list:
    """One Gaussian bell-shaped term."""
    n, d, t, eta, beta, gamma, eps = term
    de, tg = dl - eps, tau - gamma
    c = n * mp.power(tau, t) * mp.exp(-eta * de**2 - beta * tg**2)
    dd, dd1 = mp.power(dl, d), mp.power(dl, d - 1)
    a = c * dd
    a_d = c * (d * dd1 - 2 * eta * de * dd)
    d2 = d * (d - 1) * mp.power(dl, d - 2) if d >= 2 else 0
    a_dd = c * (d2 - 4 * eta * d * de * dd1 + (4 * eta**2 * de**2 - 2 * eta) * dd)
    f = t / tau - 2 * beta * tg
    return [a, a_d, a * f, a_dd, a_d * f, a * (f * f - t / tau**2 - 2 * beta)]


def nonanalytic_term_o(term: tuple, dl: mp.mpf, tau: mp.mpf) -> list | None:
    """One non-analytic term; None where Delta = 0 (the derivatives are not finite)."""
    n, a, b, beta, aa, bb, cc, dd = term
    dm = dl - 1
    u = dm * dm
    tm = tau - 1
    e1 = 1 / (2 * beta)
    ue1 = mp.power(u, e1)
    theta = (1 - tau) + aa * ue1
    ua1 = mp.power(u, a - 1)
    big = theta * theta + bb * mp.power(u, a)
    if big == 0:
        return None
    psi = mp.exp(-cc * u - dd * tm * tm)
    ue1m1 = mp.power(u, e1 - 1)
    p = aa * theta * (2 / beta) * ue1m1 + 2 * bb * a * ua1
    dd_d = dm * p
    dd_dd = (
        p
        + 4 * bb * a * (a - 1) * ua1
        + 2 * aa**2 / beta**2 * mp.power(u, 2 * e1 - 1)
        + aa * theta * (4 / beta) * (e1 - 1) * ue1m1
    )
    db = mp.power(big, b)
    db1 = mp.power(big, b - 1)
    db2 = mp.power(big, b - 2)
    b_d = b * db1 * dd_d
    b_dd = b * (db1 * dd_dd + (b - 1) * db2 * dd_d**2)
    b_t = -2 * theta * b * db1
    b_tt = 2 * b * db1 + 4 * theta**2 * b * (b - 1) * db2
    b_dt = -aa * b * (2 / beta) * db1 * dm * ue1m1 - 2 * theta * b * (b - 1) * db2 * dd_d
    p_d = -2 * cc * dm * psi
    p_dd = (2 * cc * u - 1) * 2 * cc * psi
    p_t = -2 * dd * tm * psi
    p_tt = (2 * dd * tm * tm - 1) * 2 * dd * psi
    p_dt = 4 * cc * dd * dm * tm * psi
    return [
        n * db * dl * psi,
        n * (db * (psi + dl * p_d) + b_d * dl * psi),
        n * dl * (b_t * psi + db * p_t),
        n * (db * (2 * p_d + dl * p_dd) + 2 * b_d * (psi + dl * p_d) + b_dd * dl * psi),
        n * (db * (p_t + dl * p_dt) + dl * b_d * p_t + b_t * (psi + dl * p_d) + b_dt * dl * psi),
        n * dl * (b_tt * psi + 2 * b_t * p_t + db * p_tt),
    ]


def terms_o(kind: str, terms: list, dl: mp.mpf, tau: mp.mpf) -> tuple[list, list] | None:
    """Return the sum over a set of one term kind; None if a term has no value."""
    one = {"power": power_term_o, "gauss": gauss_term_o, "nonanalytic": nonanalytic_term_o}[kind]
    v = [mp.mpf(0)] * OUTS
    s = [mp.mpf(0)] * OUTS
    for term in terms:
        parts = one(term, dl, tau)
        if parts is None:
            return None
        _acc(v, s, parts)
    return v, s


def alphar_o(fl: dict, dl: mp.mpf, tau: mp.mpf) -> tuple[list, list] | None:
    """Return the residual part: the sum of the three term kinds."""
    v = [mp.mpf(0)] * OUTS
    s = [mp.mpf(0)] * OUTS
    for kind in ("power", "gauss", "nonanalytic"):
        r = terms_o(kind, fl[kind], dl, tau)
        if r is None:
            return None
        for i in range(OUTS):
            v[i] += r[0][i]
            s[i] += r[1][i]
    return v, s


# ---------------------------------------------------------------------------------------------
# Route S: value-only functions and mpmath.diff.

ORDERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)]


def alpha0_value(ideal: dict, dl: mp.mpf, tau: mp.mpf) -> mp.mpf:
    """Return the ideal part, value only."""
    a = mp.log(dl) + ideal["a1"] + ideal["a2"] * tau + ideal["c"] * mp.log(tau)
    a += sum(n * mp.power(tau, t) for n, t in ideal["power"])
    a += sum(v * mp.log(1 - mp.exp(-th * tau)) for v, th in ideal["planck"])
    return a


def term_value(kind: str, term: tuple, dl: mp.mpf, tau: mp.mpf) -> mp.mpf:
    """One term, value only, straight from its definition."""
    if kind == "power":
        n, d, t, lam, g = term
        e = mp.exp(-g * dl**lam) if lam else 1
        return n * dl**d * mp.power(tau, t) * e
    if kind == "gauss":
        n, d, t, eta, beta, gamma, eps = term
        return (
            n
            * dl**d
            * mp.power(tau, t)
            * mp.exp(-eta * (dl - eps) ** 2 - beta * (tau - gamma) ** 2)
        )
    n, a, b, beta, aa, bb, cc, dd = term
    u = (dl - 1) ** 2
    theta = (1 - tau) + aa * mp.power(u, 1 / (2 * beta))
    big = theta**2 + bb * mp.power(u, a)
    return n * mp.power(big, b) * dl * mp.exp(-cc * u - dd * (tau - 1) ** 2)


def diff6(f: object, dl: mp.mpf, tau: mp.mpf, norm: mp.mpf = 1) -> list:
    """Return the value and the five derivatives of f(delta, tau) by mpmath.diff (route S).

    The function is divided by `norm` (a magnitude of the outputs) before mpmath.diff, so
    that tiny values (1e-200) keep their relative accuracy.
    """
    with mp.workdps(DPS_S):
        norm = mp.mpf(norm) if norm else mp.mpf(1)

        def g(x: mp.mpf, y: mp.mpf) -> mp.mpf:
            return f(x, y) / norm

        return [norm * (mp.diff(g, (dl, tau), o) if o != (0, 0) else g(dl, tau)) for o in ORDERS]


def terms_s(kind: str, terms: list, dl: mp.mpf, tau: mp.mpf, norm: mp.mpf = 1) -> list:
    """Route S of a term set."""
    return diff6(lambda x, y: sum(term_value(kind, t, x, y) for t in terms), dl, tau, norm)


def alphar_value(fl: dict, dl: mp.mpf, tau: mp.mpf) -> mp.mpf:
    """Return the residual part, value only."""
    return sum(term_value(k, t, dl, tau) for k in ("power", "gauss", "nonanalytic") for t in fl[k])


def alpha0_s(ideal: dict, dl: mp.mpf, tau: mp.mpf, norm: mp.mpf = 1) -> list:
    """Route S of the ideal part."""
    return diff6(lambda x, y: alpha0_value(ideal, x, y), dl, tau, norm)


def alphar_s(fl: dict, dl: mp.mpf, tau: mp.mpf, norm: mp.mpf = 1) -> list:
    """Route S of the residual part."""
    return diff6(lambda x, y: alphar_value(fl, x, y), dl, tau, norm)


# ---------------------------------------------------------------------------------------------
# Properties from (T, rho): route O from the derivatives, route S from the dimensional
# Helmholtz energy a(T, rho) = R T (alpha0 + alphar) by mpmath.diff.

STATE_OUT = ["p", "z", "u", "h", "s", "a", "g", "cv", "cp", "w", "dp_drho", "dp_dt", "ln_phi"]


def state_o(fl: dict, t: mp.mpf, rho: mp.mpf) -> list | str:
    """Return the 13 state outputs (STATE_OUT order), or 'NoValue'."""
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    i, _ = alpha0_o(fl["ideal"], dl, tau)
    rr = alphar_o(fl, dl, tau)
    if rr is None:
        return "NoValue"
    r = rr[0]
    big_r = fl["r"]
    rt = big_r * t
    x1, x2, x3 = dl * r[1], dl * dl * r[3], dl * tau * r[4]
    dpr = 1 + 2 * x1 + x2
    z = 1 + x1
    if dpr <= 0 or z <= 0:
        return "NoValue"
    tat = tau * (i[2] + r[2])
    ctt = tau * tau * (i[5] + r[5])
    y = 1 + x1 - x3
    w2 = rt / fl["molar_mass"] * (dpr - y * y / ctt)
    if w2 <= 0:
        return "NoValue"
    cv = -big_r * ctt
    return [
        rho * rt * z,
        z,
        rt * tat,
        rt * (z + tat),
        big_r * (tat - (i[0] + r[0])),
        rt * (i[0] + r[0]),
        rt * ((i[0] + r[0]) + z),
        cv,
        cv + big_r * (y * y / dpr),
        mp.sqrt(w2),
        rt * dpr,
        rho * big_r * y,
        r[0] + x1 - mp.log(1 + x1),
    ]


def helmholtz_value(fl: dict, t: mp.mpf, rho: mp.mpf) -> mp.mpf:
    """Return the molar Helmholtz energy a(T, rho) in J/mol."""
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    return fl["r"] * t * (alpha0_value(fl["ideal"], dl, tau) + alphar_value(fl, dl, tau))


def state_s(fl: dict, t: mp.mpf, rho: mp.mpf) -> list:
    """Route S of the 13 state outputs from a(T, rho) by mpmath.diff."""
    with mp.workdps(DPS_S):

        def f(tt: mp.mpf, rr: mp.mpf) -> mp.mpf:
            return helmholtz_value(fl, tt, rr)

        a = f(t, rho)
        a_t = mp.diff(f, (t, rho), (1, 0))
        a_r = mp.diff(f, (t, rho), (0, 1))
        a_tt = mp.diff(f, (t, rho), (2, 0))
        a_tr = mp.diff(f, (t, rho), (1, 1))
        a_rr = mp.diff(f, (t, rho), (0, 2))
        p = rho * rho * a_r
        s = -a_t
        u = a + t * s
        h = u + p / rho
        g = a + p / rho
        cv = -t * a_tt
        dp_drho = 2 * rho * a_r + rho * rho * a_rr
        dp_dt = rho * rho * a_tr
        cp = cv + t * dp_dt**2 / (rho * rho * dp_drho)
        w = mp.sqrt((dp_drho + t * dp_dt**2 / (rho * rho * cv)) / fl["molar_mass"])
        rt = fl["r"] * t
        rho_ig = p / rt
        g_ig = rt * alpha0_value(fl["ideal"], rho_ig / fl["rho_red"], fl["t_red"] / t) + rt
        return [p, p / (rho * rt), u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, (g - g_ig) / rt]


# ---------------------------------------------------------------------------------------------
# Pressure helpers for the solvers (route O formulas).


def pressure_parts(fl: dict, t: mp.mpf, rho: mp.mpf) -> tuple:
    """p, dp/drho, the magnitude of the p evaluation, and the residual derivatives."""
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    r, rs = alphar_o(fl, dl, tau)
    rt = fl["r"] * t
    p = rho * rt * (1 + dl * r[1])
    dp = rt * (1 + 2 * dl * r[1] + dl * dl * r[3])
    mag = rho * rt * (1 + dl * rs[1])
    return p, dp, mag, r, rs


def critical_point(fl: dict) -> dict:
    """Return the critical point (dp/drho = d2p/drho2 = 0), route O, checked by route S."""

    def eqs(t: mp.mpf, rho: mp.mpf) -> list:
        dl, tau = rho / fl["rho_red"], fl["t_red"] / t
        r, _ = alphar_o(fl, dl, tau)
        d3 = mp.diff(lambda x: alphar_o(fl, x, tau)[0][3], dl)
        return [1 + 2 * dl * r[1] + dl * dl * r[3], 2 * r[1] + 4 * dl * r[3] + dl * dl * d3]

    with mp.workdps(DPS_O):
        t0, r0 = fl["t_red"] * mp.mpf("1.02"), fl["rho_red"] * mp.mpf("1.04")
        t, rho = mp.findroot(eqs, (t0, r0))
        p = pressure_parts(fl, t, rho)[0]
    return {"t_crit": t, "rho_crit": rho, "p_crit": p}


def mech_roots(fl: dict, p: mp.mpf, t: mp.mpf) -> list:
    """Return the mechanically stable roots of p(rho) = p in (0, rho_max], ascending (route O)."""
    rmax = fl["rho_max"]
    grid = [rmax * mp.mpf(k) / 4000 for k in range(1, 4001)]
    grid = sorted({*grid, *(p / (fl["r"] * t) * mp.mpf(2) ** (k / 4) for k in range(-8, 60))})
    grid = [g for g in grid if 0 < g <= rmax]
    vals = [(g, *_scan_p(fl, t, g)) for g in grid]
    roots = []
    for (g0, p0, s0), (g1, p1, s1) in pairwise(vals):
        if (p0 - float(p)) * (p1 - float(p)) <= 0 and s0 > 0 and s1 > 0 and p0 != p1:
            with mp.workdps(DPS_O):
                r = mp.findroot(
                    lambda x: pressure_parts(fl, t, x)[0] - p, (g0, g1), solver="anderson"
                )
            roots.append(r)
    return roots


def _scan_p(fl: dict, t: mp.mpf, rho: mp.mpf) -> tuple:
    """P and dp/drho in float64 (only to bracket roots; the roots are refined at 60 digits)."""
    got = SCAN.press(fl, 0.0, float(t), float(rho))
    if got is None:
        return math.nan, math.nan
    return got[0], got[1]


def gibbs_res(fl: dict, t: mp.mpf, rho: mp.mpf) -> mp.mpf:
    """K = delta alphar_delta + alphar + ln delta (g/RT up to a function of T)."""
    dl, tau = rho / fl["rho_red"], fl["t_red"] / t
    r, _ = alphar_o(fl, dl, tau)
    return dl * r[1] + r[0] + mp.log(dl)


def density_o(fl: dict, p: mp.mpf, t: mp.mpf, phase: int) -> tuple | str:
    """Return the root of the phase (0 liquid, 1 vapor, 2 stable) and its noise scale or NoValue."""
    roots = mech_roots(fl, p, t)
    if not roots:
        return "NoValue"
    if phase == 0:
        r = roots[-1]
    elif phase == 1:
        r = roots[0]
    else:
        r = roots[0]
        if len(roots) > 1 and gibbs_res(fl, t, roots[-1]) < gibbs_res(fl, t, roots[0]):
            r = roots[-1]
    _, dp, mag, _, _ = pressure_parts(fl, t, r)
    return r, mag / dp, len(roots)


def density_s_residual(fl: dict, p: mp.mpf, t: mp.mpf, rho: mp.mpf) -> mp.mpf:
    """Route S: the relative residual (p_S(rho) - p) / p with p_S from mpmath.diff of a(T, rho)."""
    with mp.workdps(DPS_S):
        a_r = mp.diff(lambda r: helmholtz_value(fl, t, r), rho, 1)
        return (rho * rho * a_r - p) / p


def saturation_o(fl: dict, t: mp.mpf, start: tuple | None = None) -> tuple:
    """Saturation at T: (p, rho_l, rho_v) and the noise scales (route O)."""
    rr = fl["rho_red"]

    def jk(dl: mp.mpf) -> tuple:
        r, rs = alphar_o(fl, dl, fl["t_red"] / t)
        j = dl * (1 + dl * r[1])
        k = dl * r[1] + r[0] + mp.log(dl)
        jd = 1 + 2 * dl * r[1] + dl * dl * r[3]
        kd = 2 * r[1] + dl * r[3] + 1 / dl
        mj = dl * (1 + dl * rs[1])
        mk = dl * rs[1] + rs[0] + abs(mp.log(dl))
        return j, k, jd, kd, mj, mk

    if start is None:
        start = _saturation_start(fl, t)
    with mp.workdps(DPS_O):

        def eqs(dl_l: mp.mpf, dl_v: mp.mpf) -> list:
            a, b = jk(dl_l), jk(dl_v)
            return [a[0] - b[0], a[1] - b[1]]

        dl_l, dl_v = mp.findroot(eqs, (start[0] / rr, start[1] / rr))
        jl, jv = jk(dl_l), jk(dl_v)
        m = mp.matrix([[jl[2], -jv[2]], [jl[3], -jv[3]]])
        inv = m**-1
        noise = [jl[4] + jv[4], jl[5] + jv[5]]
        n_l = abs(inv[0, 0]) * noise[0] + abs(inv[0, 1]) * noise[1]
        n_v = abs(inv[1, 0]) * noise[0] + abs(inv[1, 1]) * noise[1]
        p, dp, mag, _, _ = pressure_parts(fl, t, dl_v * rr)
    return (p, dl_l * rr, dl_v * rr), (mag + dp * n_v * rr, n_l * rr, n_v * rr)


def _saturation_start(fl: dict, t: mp.mpf) -> tuple:
    """Return a start for the oracle from a float64 scan: the two roots of equal Gibbs energy."""
    rmax = float(fl["rho_max"])
    grid = [rmax * k / 6000 for k in range(1, 6001)]
    vals = [(g, *_scan_p(fl, t, g)) for g in grid]
    spin = [i for i in range(1, len(vals)) if (vals[i][2] > 0) != (vals[i - 1][2] > 0)]
    p_hi = vals[spin[0]][1]
    p_lo = max(vals[spin[1]][1], p_hi * 1e-6)

    def roots_at(pg: float) -> list:
        out = []
        for (g0, p0, s0), (g1, p1, s1) in pairwise(vals):
            if (p0 - pg) * (p1 - pg) <= 0 and s0 > 0 and s1 > 0 and p0 != p1:
                out.append(g0 + (g1 - g0) * (pg - p0) / (p1 - p0))
        return out

    def k_of(rho: float) -> float:
        return float(gibbs_res(fl, t, mp.mpf(rho)))

    lo, hi = p_lo, p_hi
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        r = roots_at(mid)
        if k_of(r[0]) > k_of(r[-1]):
            hi = mid
        else:
            lo = mid
    r = roots_at(0.5 * (lo + hi))
    return mp.mpf(r[-1]), mp.mpf(r[0])


def saturation_s_residual(fl: dict, t: mp.mpf, rho_l: mp.mpf, rho_v: mp.mpf) -> tuple:
    """Route S: relative pressure difference and Gibbs difference / RT of the two phases."""
    with mp.workdps(DPS_S):

        def pg(rho: mp.mpf) -> tuple:
            a = helmholtz_value(fl, t, rho)
            a_r = mp.diff(lambda r: helmholtz_value(fl, t, r), rho, 1)
            p = rho * rho * a_r
            return p, a + p / rho

        pl, gl = pg(rho_l)
        pv, gv = pg(rho_v)
        return (pl - pv) / pv, (gl - gv) / (fl["r"] * t)


def saturation_p_o(fl: dict, p: mp.mpf, t0: mp.mpf, start: tuple) -> tuple:
    """Saturation at p: (t, rho_l, rho_v) and the noise scales (route O)."""
    rr, tr = fl["rho_red"], fl["t_red"]

    def parts(t: mp.mpf, rho: mp.mpf) -> tuple:
        dl, tau = rho / rr, tr / t
        r, rs = alphar_o(fl, dl, tau)
        rt = fl["r"] * t
        pp = rho * rt * (1 + dl * r[1])
        dp_drho = rt * (1 + 2 * dl * r[1] + dl * dl * r[3])
        dp_dt = rho * fl["r"] * (1 + dl * r[1] - dl * tau * r[4])
        k = dl * r[1] + r[0] + mp.log(dl)
        dk_drho = (2 * r[1] + dl * r[3] + 1 / dl) / rr
        dk_dt = -(tau / t) * (dl * r[4] + r[2])
        mp_ = rho * rt * (1 + dl * rs[1])
        mk = dl * rs[1] + rs[0] + abs(mp.log(dl))
        return pp, dp_drho, dp_dt, k, dk_drho, dk_dt, mp_, mk

    with mp.workdps(DPS_O):

        def eqs(t: mp.mpf, rl: mp.mpf, rv: mp.mpf) -> list:
            a, b = parts(t, rl), parts(t, rv)
            return [a[0] / p - 1, b[0] / p - 1, a[3] - b[3]]

        t, rl, rv = mp.findroot(eqs, (t0, start[0], start[1]))
        a, b = parts(t, rl), parts(t, rv)
        m = mp.matrix(
            [[a[2] / p, a[1] / p, 0], [b[2] / p, 0, b[1] / p], [a[5] - b[5], a[4], -b[4]]]
        )
        inv = m**-1
        noise = [a[6] / p, b[6] / p, a[7] + b[7]]
        sc = [sum(abs(inv[i, j]) * noise[j] for j in range(3)) for i in range(3)]
    return (t, rl, rv), tuple(sc)


def ancillary_o(kind: int, terms: list, t_crit: mp.mpf, x_crit: mp.mpf, t: mp.mpf) -> tuple:
    """Ancillary value (kind 0 pressure, 1 liquid density, 2 vapor density) and its scale."""
    theta = (t_crit - t) / t_crit
    parts = [n * mp.power(theta, tt) for n, tt in terms]
    s = sum(parts)
    m = sum(abs(q) for q in parts)
    if kind == 0:
        v = x_crit * mp.exp(t_crit / t * s)
        return v, v * (1 + t_crit / t * m)
    if kind == 1:
        v = x_crit * (1 + s)
        return v, x_crit * (1 + m)
    v = x_crit * mp.exp(s)
    return v, v * (1 + m)


def ancillary_s(kind: int, terms: list, t_crit: mp.mpf, x_crit: mp.mpf, t: mp.mpf) -> mp.mpf:
    """Route S of an ancillary: the same formula at 110 digits with exp(t ln theta)."""
    with mp.workdps(DPS_S):
        theta = 1 - t / t_crit
        s = sum(n * mp.exp(tt * mp.log(theta)) if theta > 0 else 0 for n, tt in terms)
        if kind == 0:
            return x_crit * mp.exp(t_crit / t * s)
        if kind == 1:
            return x_crit * (1 + s)
        return x_crit * mp.exp(s)


def virial_o(fl: dict, t: mp.mpf) -> tuple:
    """B and C (route O: the residual derivatives at delta = 0) and their scales."""
    r, rs = alphar_o(fl, mp.mpf(0), fl["t_red"] / t)
    rr = fl["rho_red"]
    return (r[1] / rr, r[3] / rr**2), (rs[1] / rr, rs[3] / rr**2)


def virial_s(fl: dict, t: mp.mpf) -> tuple:
    """Route S of B and C: mpmath.diff of the residual value at delta = 0."""
    tau = fl["t_red"] / t
    with mp.workdps(DPS_S):

        def f(x: mp.mpf) -> mp.mpf:
            return alphar_value(fl, x, tau)

        rr = fl["rho_red"]
        return mp.diff(f, 0, 1) / rr, mp.diff(f, 0, 2) / rr**2


def boyle_o(fl: dict, t_lo: mp.mpf, t_hi: mp.mpf) -> tuple | str:
    """Return the Boyle temperature in [t_lo, t_hi] and its noise scale, or NoValue."""
    b_lo, b_hi = virial_o(fl, t_lo)[0][0], virial_o(fl, t_hi)[0][0]
    if b_lo * b_hi > 0:
        return "NoValue"
    with mp.workdps(DPS_O):
        t = mp.findroot(lambda x: virial_o(fl, x)[0][0], (t_lo, t_hi), solver="anderson")
        slope = mp.diff(lambda x: virial_o(fl, x)[0][0], t)
        return t, abs(virial_o(fl, t)[1][0] / slope)
