//! The saturation state at a given temperature (vapor-liquid equilibrium of a pure fluid).
//!
//! Status: planned. Row `SATURATION-AT-T` writes this module and its test file
//! `tests/saturation.rs`, and sets `status: implemented` in `spec/saturation.yaml`. Nothing
//! else is in this file yet.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). `t` in K; the start densities and the
//! results in mol/m^3, `p` in Pa.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Saturation<T> { pub p: T, pub rho_l: T, pub rho_v: T, pub iterations: u32 }
//! pub fn saturation_t<T: Float>(fluid: &Fluid<'_, T>, t: T, rho_l0: T, rho_v0: T) -> Result<Saturation<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/saturation.yaml` | `saturation_t` | `saturation_t (fluid, t, rho_l0, rho_v0, out)`: out 0 `p`, 1 `rho_l`, 2 `rho_v` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `t` finite, greater than 0
//! and less than `fluid.t_crit` (name `t`); `rho_l0` finite and greater than 0 (`rho_l0`);
//! `rho_v0` finite, greater than 0 and less than `rho_l0` (`rho_v0`).
//!
//! Method: Newton on the reduced densities for equal pressure and equal Gibbs energy in the
//! form of Akasaka (2008) (keep it: the tolerance factors of the fixture rows were measured
//! for it with a float mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! tau = t_red / t;  dl = rho_l0 / rho_red;  dv = rho_v0 / rho_red;  prev = +infinity
//! at a delta: r = alphar(&fluid.residual, delta, tau)?; x1 = delta r.a_d
//!     J = delta (1 + x1);  K = x1 + r.a + ln(delta)
//!     Jd = 1 + 2 x1 + delta delta r.a_dd;  Kd = 2 r.a_d + delta r.a_dd + 1 / delta
//! up to 100 steps (iterations = the step count):
//!     det = Jd_v Kd_l - Jd_l Kd_v;  dk = K_v - K_l;  dj = J_v - J_l
//!     sl = (dk Jd_v - dj Kd_v) / det;  sv = (dk Jd_l - dj Kd_l) / det
//!     dl = dl + sl;  dv = dv + sv
//!     not (dl > dv > 0) or not finite: Error::NoConvergence
//!     e = max(|sl| / dl, |sv| / dv)
//!     e <= 4 eps, or (e <= 1024 eps and e >= prev): stop;  prev = e
//! 100 steps: Error::NoConvergence
//! dl - dv <= 2^-20 dl: Error::NoConvergence (the trivial solution)
//! p = rho_v R t (1 + x1 at dv);  rho_l = dl rho_red;  rho_v = dv rho_red
//! ```
//!
//! The start densities come from the caller (for example from the ancillary equations of the
//! module `ancillary`). Near the critical temperature the start must be close: the fixture
//! starts are 5 % of the density gap outside the solution.
