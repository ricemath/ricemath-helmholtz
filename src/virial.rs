//! The second and third virial coefficients and the Boyle temperature.
//!
//! Status: planned. Row `VIRIAL-COEFFICIENTS` writes this module and its test file
//! `tests/virial.rs`, and sets `status: implemented` in `spec/virial.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `t` in K; `B` in m^3/mol; `C` in m^6/mol^2.
//!
//! ```text
//! pub fn virial_b<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error>
//! pub fn virial_c<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error>
//! pub fn boyle_temperature<T: Float>(fluid: &Fluid<'_, T>, t_lo: T, t_hi: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/virial.yaml` | the three | `virial_b (fluid, t)`, `virial_c (fluid, t)`, `boyle_temperature (fluid, t_lo, t_hi)` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `virial_b`, `virial_c`: `t`
//! finite and greater than 0 (`t`); `boyle_temperature`: `t_lo` finite and greater than 0
//! (`t_lo`), `t_hi` finite and greater than `t_lo` (`t_hi`).
//!
//! Method (keep it: the tolerance factors were measured for it with a float mirror,
//! `tools/oracle/mirror.py`). The seed function `alphar` accepts `delta = 0` and gives the
//! limits there:
//!
//! ```text
//! r = alphar(&fluid.residual, 0, t_red / t)?
//! virial_b = r.a_d / rho_red;   virial_c = r.a_dd / (rho_red rho_red)
//! boyle_temperature: b_lo = B(t_lo); b_hi = B(t_hi); b_lo = 0: t_lo; b_hi = 0: t_hi
//!     (b_lo > 0) == (b_hi > 0): Error::NoValue (no sign change)
//!     lo = t_lo; hi = t_hi; up to 200 times: m = lo + (hi - lo) / 2   (as lo + HALF (hi - lo))
//!         m <= lo or m >= hi: return m;  bm = B(m); bm = 0: return m
//!         (bm > 0) == (b_lo > 0): lo = m, b_lo = bm; else hi = m
//!     return m
//! ```
