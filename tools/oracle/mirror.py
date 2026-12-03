"""A float mirror of the methods of the crate (numpy scalars, float64 or float32).

The seed functions (`alpha0`, the three term kinds, `alphar`) mirror `src/ideal.rs` and
`src/residual.rs`; the other functions mirror the methods written in the stub module docs.
The generator runs each method in the type of a fixture file and sets the tolerance factor
`k` of a function from the largest error. This is not code under test and not a route.
"""

from __future__ import annotations

import math

import numpy as np

STEPS_NEWTON = 200
STEPS_SAT = 100
NOISE = 2.0**10


class Mirror:
    """The methods in one float type."""

    def __init__(self, dtype: type) -> None:
        """Use `dtype` (numpy.float64 or numpy.float32) for every operation."""
        self.f = dtype
        self.eps = self.f(np.finfo(dtype).eps)
        self.one = self.f(1)
        self.two = self.f(2)
        self.four = self.f(4)
        self.half = self.f(0.5)

    def c(self, x: object) -> np.floating:
        """`x` in the type (from an mpf or a float)."""
        return self.f(float(x))

    def powi(self, x: np.floating, k: int) -> np.floating:
        """`x^k` by k multiplications in order."""
        r = self.one
        for _ in range(k):
            r = r * x
        return r

    # -- seed -----------------------------------------------------------------------------

    def alpha0(self, ideal: dict, dl: np.floating, tau: np.floating) -> list:
        """Mirror of `ideal::alpha0`."""
        a1, a2, cc = self.c(ideal["a1"]), self.c(ideal["a2"]), self.c(ideal["c"])
        tau2 = tau * tau
        a = np.log(dl) + a1 + a2 * tau + cc * np.log(tau)
        a_t = a2 + cc / tau
        a_tt = -(cc / tau2)
        for n_raw, t_raw in ideal["power"]:
            n, t = self.c(n_raw), self.c(t_raw)
            p = n * np.power(tau, t)
            a = a + p
            a_t = a_t + t * p / tau
            a_tt = a_tt + t * (t - self.one) * p / tau2
        ln2 = self.f(math.log(2.0))
        for v_raw, th_raw in ideal["planck"]:
            v, th = self.c(v_raw), self.c(th_raw)
            x = th * tau
            q = np.exp(-x)
            m = np.expm1(-x)
            lam = np.log(-m) if x <= ln2 else np.log1p(-q)
            a = a + v * lam
            a_t = a_t + v * th * (q / -m)
            a_tt = a_tt - v * th * th * (q / (m * m))
        return [a, self.one / dl, a_t, -(self.one / (dl * dl)), self.f(0), a_tt]

    def _second(self, d: int, dl: np.floating) -> np.floating:
        if d >= 2:
            return self.f(d) * self.f(d - 1) * self.powi(dl, d - 2)
        return self.f(0)

    def power_one(self, term: tuple, dl: np.floating, tau: np.floating) -> list:
        """Mirror of one power term."""
        n, d, t, lam, g = term
        n, t, g = self.c(n), self.c(t), self.c(g)
        if lam == 0:
            gg, h, e = self.f(0), self.f(0), self.one
        else:
            ll = self.f(lam)
            dll = g * self.powi(dl, lam)
            gg, h, e = ll * dll, ll * g * self.powi(dl, lam - 1), np.exp(-dll)
        df = self.f(d)
        c = n * np.power(tau, t) * e
        dd = self.powi(dl, d)
        dd1 = self.powi(dl, d - 1)
        a = c * dd
        a_d = c * (df * dd1 - dd * h)
        shift = self.two * df - self.one + self.f(lam)
        a_dd = c * (self._second(d, dl) + dd1 * h * (gg - shift))
        return [a, a_d, t * a / tau, a_dd, t * a_d / tau, t * (t - self.one) * a / (tau * tau)]

    def gauss_one(self, term: tuple, dl: np.floating, tau: np.floating) -> list:
        """Mirror of one Gaussian term."""
        n, d, t, eta, beta, gamma, eps = term
        n, t, eta, beta, gamma, eps = (self.c(x) for x in (n, t, eta, beta, gamma, eps))
        de = dl - eps
        tg = tau - gamma
        c = n * np.power(tau, t) * np.exp(-(eta * de * de) - beta * tg * tg)
        df = self.f(d)
        dd = self.powi(dl, d)
        dd1 = self.powi(dl, d - 1)
        two, four = self.two, self.four
        a = c * dd
        a_d = c * (df * dd1 - two * eta * de * dd)
        a_dd = c * (
            self._second(d, dl)
            - four * eta * df * de * dd1
            + (four * eta * eta * de * de - two * eta) * dd
        )
        f = t / tau - two * beta * tg
        return [a, a_d, a * f, a_dd, a_d * f, a * (f * f - t / (tau * tau) - two * beta)]

    def nonanalytic_one(self, term: tuple, dl: np.floating, tau: np.floating) -> list | None:
        """Mirror of one non-analytic term; None where Delta = 0."""
        n, a, b, beta, aa, bb, cc, dd = (self.c(x) for x in term)
        one, two, four = self.one, self.two, self.four
        dm = dl - one
        u = dm * dm
        e1 = self.half / beta
        ue1 = np.power(u, e1)
        ue1m1 = np.power(u, e1 - one)
        ua1 = np.power(u, a - one)
        theta = (one - tau) + aa * ue1
        big = theta * theta + bb * u * ua1
        if big <= 0:
            return None
        p = aa * theta * (two / beta) * ue1m1 + two * bb * a * ua1
        dl_d = dm * p
        dl_dd = (
            p
            + four * bb * a * (a - one) * ua1
            + two * aa * aa / (beta * beta) * np.power(u, two * e1 - one)
            + aa * theta * (four / beta) * (e1 - one) * ue1m1
        )
        db = np.power(big, b)
        db1 = db / big
        db2 = db1 / big
        bm1 = b - one
        b_d = b * db1 * dl_d
        b_dd = b * (db1 * dl_dd + bm1 * db2 * dl_d * dl_d)
        b_t = -two * theta * b * db1
        b_tt = two * b * db1 + four * theta * theta * b * bm1 * db2
        b_dt = -(aa * b * (two / beta) * db1 * dm * ue1m1) - two * theta * b * bm1 * db2 * dl_d
        tm = tau - one
        psi = np.exp(-(cc * u) - dd * tm * tm)
        p_d = -two * cc * dm * psi
        p_dd = (two * cc * u - one) * two * cc * psi
        p_t = -two * dd * tm * psi
        p_tt = (two * dd * tm * tm - one) * two * dd * psi
        p_dt = four * cc * dd * dm * tm * psi
        return [
            n * db * dl * psi,
            n * (db * (psi + dl * p_d) + b_d * dl * psi),
            n * dl * (b_t * psi + db * p_t),
            n * (db * (two * p_d + dl * p_dd) + two * b_d * (psi + dl * p_d) + b_dd * dl * psi),
            n
            * (db * (p_t + dl * p_dt) + dl * b_d * p_t + b_t * (psi + dl * p_d) + b_dt * dl * psi),
            n * dl * (b_tt * psi + two * b_t * p_t + db * p_tt),
        ]

    def terms(self, kind: str, terms: list, dl: np.floating, tau: np.floating) -> list | None:
        """Mirror of `power_terms`, `gauss_terms`, `nonanalytic_terms`."""
        one = {
            "power": self.power_one,
            "gauss": self.gauss_one,
            "nonanalytic": self.nonanalytic_one,
        }[kind]
        s = [self.f(0)] * 6
        for term in terms:
            parts = one(term, dl, tau)
            if parts is None:
                return None
            s = [x + y for x, y in zip(s, parts, strict=True)]
        return s

    def alphar(self, fl: dict, dl: np.floating, tau: np.floating) -> list | None:
        """Mirror of `residual::alphar`: (power + gauss) + nonanalytic."""
        p = self.terms("power", fl["power"], dl, tau)
        g = self.terms("gauss", fl["gauss"], dl, tau)
        n = self.terms("nonanalytic", fl["nonanalytic"], dl, tau)
        if p is None or g is None or n is None:
            return None
        return [(x + y) + z for x, y, z in zip(p, g, n, strict=True)]

    # -- state (row STATE-PROPERTIES-FROM-T-RHO) ----------------------------------------

    def state(self, fl: dict, t: np.floating, rho: np.floating) -> list | None:
        """Mirror of the method of `src/state.rs`."""
        one, two = self.one, self.two
        big_r = self.c(fl["r"])
        dl = rho / self.c(fl["rho_red"])
        tau = self.c(fl["t_red"]) / t
        i = self.alpha0(fl["ideal"], dl, tau)
        r = self.alphar(fl, dl, tau)
        if r is None:
            return None
        rt = big_r * t
        x1 = dl * r[1]
        x2 = dl * dl * r[3]
        x3 = dl * tau * r[4]
        dpr = one + two * x1 + x2
        z = one + x1
        if not (dpr > 0 and z > 0):
            return None
        tat = tau * (i[2] + r[2])
        ctt = tau * tau * (i[5] + r[5])
        y = one + x1 - x3
        w2 = rt / self.c(fl["molar_mass"]) * (dpr - y * y / ctt)
        if not w2 > 0:
            return None
        ar = i[0] + r[0]
        cv = -big_r * ctt
        out = [
            rho * rt * z,
            z,
            rt * tat,
            rt * (z + tat),
            big_r * (tat - ar),
            rt * ar,
            rt * (ar + z),
            cv,
            cv + big_r * (y * y / dpr),
            np.sqrt(w2),
            rt * dpr,
            rho * big_r * y,
            r[0] + x1 - np.log1p(x1),
        ]
        return out if all(np.isfinite(v) for v in out) else None

    # -- density (row DENSITY-FROM-P-T) ----------------------------------------------------

    def press(self, fl: dict, p: np.floating, t: np.floating, rho: np.floating) -> tuple | None:
        """Mirror of the pressure residual at a density."""
        dl = rho / self.c(fl["rho_red"])
        tau = self.c(fl["t_red"]) / t
        r = self.alphar(fl, dl, tau)
        if r is None:
            return None
        rt = self.c(fl["r"]) * t
        x1 = dl * r[1]
        f = rho * rt * (self.one + x1) - p
        s = rt * (self.one + self.two * x1 + dl * dl * r[3])
        k = x1 + r[0] + np.log(dl)
        return f, s, k

    def _branch(self, fl: dict, p: np.floating, t: np.floating, rho: np.floating) -> tuple | None:
        """Newton from `rho`; None when the branch has no root."""
        rmax = self.c(fl["rho_max"])
        prev = math.inf
        for _ in range(STEPS_NEWTON):
            got = self.press(fl, p, t, rho)
            if got is None or not got[1] > 0:
                return None
            step = got[0] / got[1]
            new = rho - step
            if not (new > 0 and new <= rmax):
                return None
            a = abs(step)
            if a <= self.four * self.eps * new or (a <= NOISE * self.eps * new and a >= prev):
                got = self.press(fl, p, t, new)
                return (new, got[2]) if got is not None else None
            prev = a
            rho = new
        return None

    def density(self, fl: dict, p: np.floating, t: np.floating, phase: int) -> np.floating | None:
        """Mirror of the method of `src/density.rs` (0 liquid, 1 vapor, 2 stable)."""
        rt = self.c(fl["r"]) * t
        vap = self._branch(fl, p, t, p / rt)
        top = self.press(fl, p, t, self.c(fl["rho_max"]))
        liq = None
        if top is not None and top[0] >= 0:
            liq = self._branch(fl, p, t, self.c(fl["rho_max"]))
        if vap is None and liq is None:
            return None
        if phase == 0:
            return (liq or vap)[0]
        if phase == 1:
            return (vap or liq)[0]
        if vap is None or liq is None:
            return (vap or liq)[0]
        same = abs(liq[0] - vap[0]) <= NOISE * self.eps * liq[0]
        return liq[0] if (not same and liq[1] < vap[1]) else vap[0]

    # -- saturation (rows SATURATION-AT-T and SATURATION-AT-P) -------------------------

    def _jk(self, fl: dict, dl: np.floating, tau: np.floating) -> tuple | None:
        r = self.alphar(fl, dl, tau)
        if r is None:
            return None
        one, two = self.one, self.two
        x1 = dl * r[1]
        return (
            dl * (one + x1),
            x1 + r[0] + np.log(dl),
            one + two * x1 + dl * dl * r[3],
            two * r[1] + dl * r[3] + one / dl,
            x1,
        )

    def saturation_t(
        self, fl: dict, t: np.floating, rl0: np.floating, rv0: np.floating
    ) -> list | None:
        """Mirror of the method of `src/saturation.rs`: [p, rho_l, rho_v]."""
        rr = self.c(fl["rho_red"])
        tau = self.c(fl["t_red"]) / t
        dl, dv = rl0 / rr, rv0 / rr
        prev = math.inf
        for _ in range(STEPS_SAT):
            a, b = self._jk(fl, dl, tau), self._jk(fl, dv, tau)
            if a is None or b is None:
                return None
            det = b[2] * a[3] - a[2] * b[3]
            dk = b[1] - a[1]
            dj = b[0] - a[0]
            sl = (dk * b[2] - dj * b[3]) / det
            sv = (dk * a[2] - dj * a[3]) / det
            dl = dl + sl
            dv = dv + sv
            if not (dl > dv and dv > 0 and np.isfinite(dl)):
                return None
            e = max(abs(sl) / dl, abs(sv) / dv)
            if e <= self.four * self.eps or (e <= NOISE * self.eps and e >= prev):
                break
            prev = e
        else:
            return None
        if dl - dv <= self.f(2.0**-20) * dl:
            return None
        b = self._jk(fl, dv, tau)
        rv = dv * rr
        return [rv * self.c(fl["r"]) * t * (self.one + b[4]), dl * rr, rv]

    def _parts(self, fl: dict, t: np.floating, rho: np.floating) -> tuple | None:
        rr = self.c(fl["rho_red"])
        dl = rho / rr
        tau = self.c(fl["t_red"]) / t
        r = self.alphar(fl, dl, tau)
        if r is None:
            return None
        one, two = self.one, self.two
        big_r = self.c(fl["r"])
        rt = big_r * t
        x1 = dl * r[1]
        return (
            rho * rt * (one + x1),
            rt * (one + two * x1 + dl * dl * r[3]),
            rho * big_r * (one + x1 - dl * tau * r[4]),
            x1 + r[0] + np.log(dl),
            (two * r[1] + dl * r[3] + one / dl) / rr,
            -(tau / t) * (dl * r[4] + r[2]),
        )

    @staticmethod
    def det3(m: list) -> np.floating:
        """Return the 3x3 determinant by cofactor expansion along the first row."""
        (a, b, c), (d, e, f), (g, h, i) = m
        return a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)

    def saturation_p(
        self, fl: dict, p: np.floating, t0: np.floating, rl0: np.floating, rv0: np.floating
    ) -> list | None:
        """Mirror of the method of `src/saturation_p.rs`: [t, rho_l, rho_v]."""
        x = [t0, rl0, rv0]
        tc = self.c(fl["t_crit"])
        prev = math.inf
        zero = self.f(0)
        for _ in range(STEPS_SAT):
            a, b = self._parts(fl, x[0], x[1]), self._parts(fl, x[0], x[2])
            if a is None or b is None:
                return None
            f = [-(a[0] / p - self.one), -(b[0] / p - self.one), -(a[3] - b[3])]
            m = [[a[2] / p, a[1] / p, zero], [b[2] / p, zero, b[1] / p], [a[5] - b[5], a[4], -b[4]]]
            det = self.det3(m)
            s = []
            for j in range(3):
                mj = [[f[i] if k == j else m[i][k] for k in range(3)] for i in range(3)]
                s.append(self.det3(mj) / det)
            lam = self.one
            for _ in range(30):
                new = [x[i] + lam * s[i] for i in range(3)]
                if 0 < new[0] < tc and new[1] > new[2] > 0:
                    break
                lam = lam * self.half
            else:
                return None
            e = max(abs(lam * s[i]) / new[i] for i in range(3))
            x = new
            if e <= self.four * self.eps or (e <= NOISE * self.eps and e >= prev):
                return x
            prev = e
        return None

    # -- ancillary, virial, flash --------------------------------------------------------

    def ancillary(
        self, kind: int, terms: list, t_crit: np.floating, x_crit: np.floating, t: np.floating
    ) -> np.floating:
        """Mirror of `ancillary_pressure` (0), `ancillary_liquid_density` (1), and vapor (2)."""
        theta = (t_crit - t) / t_crit
        s = self.f(0)
        for n, tt in terms:
            s = s + self.c(n) * np.power(theta, self.c(tt))
        if kind == 0:
            return x_crit * np.exp(t_crit / t * s)
        if kind == 1:
            return x_crit * (self.one + s)
        return x_crit * np.exp(s)

    def virial(self, fl: dict, t: np.floating) -> tuple:
        """Mirror of `virial_b` and `virial_c`."""
        rr = self.c(fl["rho_red"])
        r = self.alphar(fl, self.f(0), self.c(fl["t_red"]) / t)
        return r[1] / rr, r[3] / (rr * rr)

    def boyle(self, fl: dict, lo: np.floating, hi: np.floating) -> np.floating | None:
        """Mirror of `boyle_temperature` (bisection to adjacent values)."""
        b_lo = self.virial(fl, lo)[0]
        b_hi = self.virial(fl, hi)[0]
        if b_lo == 0:
            return lo
        if b_hi == 0:
            return hi
        if (b_lo > 0) == (b_hi > 0):
            return None
        m = lo
        for _ in range(STEPS_NEWTON):
            m = lo + self.half * (hi - lo)
            if m <= lo or m >= hi:
                return m
            bm = self.virial(fl, m)[0]
            if bm == 0:
                return m
            if (bm > 0) == (b_lo > 0):
                lo, b_lo = m, bm
            else:
                hi = m
        return m

    def flash(self, fl: dict, p: np.floating, t: np.floating) -> list | None:
        """Mirror of `flash_pt`: [rho, phase, the 13 state outputs]."""
        rho = self.density(fl, p, t, 2)
        if rho is None:
            return None
        st = self.state(fl, t, rho)
        if st is None:
            return None
        if t > self.c(fl["t_crit"]) and p > self.c(fl["p_crit"]):
            ph = 2
        elif rho > self.c(fl["rho_crit"]):
            ph = 0
        else:
            ph = 1
        return [rho, self.f(ph), *st]
