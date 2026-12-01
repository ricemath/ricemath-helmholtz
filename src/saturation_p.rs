//! The saturation state at a given pressure: the saturation temperature and the two densities.
//!
//! Status: planned. Row `SATURATION-AT-P` writes this module and its test file
//! `tests/saturation_p.rs`, and sets `status: implemented` in `spec/saturation_p.yaml`.
//! Nothing else is in this file yet.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). `p` in Pa; temperatures in K; densities in
//! mol/m^3.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct SaturationP<T> { pub t: T, pub rho_l: T, pub rho_v: T, pub iterations: u32 }
//! pub fn saturation_p<T: Float>(fluid: &Fluid<'_, T>, p: T, t0: T, rho_l0: T, rho_v0: T) -> Result<SaturationP<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/saturation_p.yaml` | `saturation_p` | `saturation_p (fluid, p, t0, rho_l0, rho_v0, out)`: out 0 `t`, 1 `rho_l`, 2 `rho_v` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` finite, greater than 0
//! and less than `fluid.p_crit` (name `p`); `t0` finite, greater than 0 and less than
//! `fluid.t_crit` (`t0`); `rho_l0` finite and greater than 0 (`rho_l0`); `rho_v0` finite,
//! greater than 0 and less than `rho_l0` (`rho_v0`).
//!
//! Method: Newton on `(T, rho_l, rho_v)` with a 3 x 3 solve by Cramer's rule and step halving
//! (keep it: the tolerance factors of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! parts(t, rho): delta = rho / rho_red; tau = t_red / t; r = alphar(..)?; rt = R t; x1 = delta r.a_d
//!     pp = rho rt (1 + x1);  pr = rt (1 + 2 x1 + delta delta r.a_dd)
//!     pt = rho R (1 + x1 - delta tau r.a_dt);  k = x1 + r.a + ln(delta)
//!     kr = (2 r.a_d + delta r.a_dd + 1 / delta) / rho_red;  kt = -(tau / t) (delta r.a_dt + r.a_t)
//! x = (t0, rho_l0, rho_v0); prev = +infinity
//! up to 100 steps (iterations = the step count): a = parts(x.t, x.rho_l); b = parts(x.t, x.rho_v)
//!     f = [-(a.pp / p - 1), -(b.pp / p - 1), -(a.k - b.k)]
//!     m = [[a.pt / p, a.pr / p, 0], [b.pt / p, 0, b.pr / p], [a.kt - b.kt, a.kr, -b.kr]]
//!     det3([[a, b, c], [d, e, f], [g, h, i]]) = a (e i - f h) - b (d i - f g) + c (d h - e g)
//!     s_j = det3(m with column j replaced by f) / det3(m), j = 0, 1, 2
//!     lam = 1; up to 30 times: new = x + lam s; accept when 0 < new.t < t_crit and
//!         new.rho_l > new.rho_v > 0; else lam = lam / 2.   30 times: Error::NoConvergence
//!     e = max_j |lam s_j| / new_j;  x = new
//!     e <= 4 eps, or (e <= 1024 eps and e >= prev): return x;  prev = e
//! 100 steps: Error::NoConvergence
//! ```
