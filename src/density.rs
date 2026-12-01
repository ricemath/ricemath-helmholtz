//! The density from `(p, T)`: the root of `p(T, rho) = p` of the asked phase.
//!
//! Status: planned. Row `DENSITY-FROM-P-T` writes this module and its test file
//! `tests/density.rs`, and sets `status: implemented` in `spec/density.yaml`. Nothing else
//! is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `p` in Pa, `t` in K, the result in mol/m^3.
//!
//! ```text
//! pub fn density_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T, phase: Phase) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/density.yaml` | `density_pt` | `density_pt (fluid, p, t, phase)`: the density; phase 0 `Liquid`, 1 `Vapor`, 2 `Stable` |
//!
//! Definition: the mechanically stable roots (`dp/drho > 0`) of `p(T, rho) = p` in
//! `(0, rho_max]`. `Vapor`: the vapor branch root, else the liquid branch root. `Liquid`: the
//! liquid branch root, else the vapor branch root. `Stable`: of the two, the root of least
//! Gibbs energy (the vapor root on a tie, or when the two are the same root); one root: that
//! root. No root: `Error::NoValue`.
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` and `t` finite and
//! greater than 0 (names `p`, `t`).
//!
//! Method (keep it: the tolerance factors of the fixture rows were measured for it with a
//! float mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! press(rho): delta = rho / rho_red; r = alphar(&fluid.residual, delta, tau)?; x1 = delta r.a_d
//!     f = rho rt (1 + x1) - p;  s = rt (1 + 2 x1 + delta delta r.a_dd);  k = x1 + r.a + ln(delta)
//! branch(rho0): rho = rho0; prev = +infinity
//!     up to 200 steps: (f, s) = press(rho); s <= 0 (or NoValue): no root on this branch
//!         step = f / s; new = rho - step; new <= 0 or new > rho_max: no root on this branch
//!         |step| <= 4 eps new, or (|step| <= 1024 eps new and |step| >= prev): the root is new
//!         prev = |step|; rho = new
//!     200 steps: no root on this branch
//! vapor branch: branch(p / (R t))  (Newton from the ideal-gas density)
//! liquid branch: f of press(rho_max) >= 0: branch(rho_max), else no root
//! Stable with two roots: |rho_l - rho_v| <= 1024 eps rho_l: vapor; k(rho_l) < k(rho_v): liquid
//!     (k is the Gibbs energy / RT up to a function of T); else vapor
//! ```
