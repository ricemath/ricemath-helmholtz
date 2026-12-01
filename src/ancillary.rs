//! Ancillary equations: the vapor pressure and the saturated liquid and vapor densities as
//! sums of powers of `theta = 1 - T / t_crit`. They give start values for the saturation
//! solvers; they are fits, not the equation of state.
//!
//! Status: planned. Row `ANCILLARY-EQUATIONS` writes this module and its test file
//! `tests/ancillary.rs`, and sets `status: implemented` in `spec/ancillary.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `t`, `t_crit` in K; `p_crit` in Pa;
//! `rho_crit` in mol/m^3.
//!
//! ```text
//! pub fn ancillary_pressure<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, p_crit: T, t: T) -> Result<T, Error>
//! pub fn ancillary_liquid_density<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: T) -> Result<T, Error>
//! pub fn ancillary_vapor_density<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/ancillary.yaml` | the three | `<function> (set, t_crit, x_crit, t)`: the value (`x_crit` is `p_crit` or `rho_crit`) |
//!
//! Input rules (checked first, in this order): each term: `n` finite (name `n`), `t` finite
//! and greater than 0 (name `t`); `t_crit` finite and greater than 0 (`t_crit`); `p_crit` or
//! `rho_crit` finite and greater than 0 (its name); `t` finite, greater than 0 and at most
//! `t_crit` (`t`). A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it and its order of operations: the tolerance factors were measured for it
//! with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! theta = (t_crit - t) / t_crit       (not 1 - t / t_crit: near t_crit it keeps the digits)
//! s = 0; for each term in slice order: s = s + n powf(theta, term.t)
//! ancillary_pressure:        p_crit exp(t_crit / t s)
//! ancillary_liquid_density:  rho_crit (1 + s)
//! ancillary_vapor_density:   rho_crit exp(s)
//! ```
