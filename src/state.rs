//! The thermodynamic state from `(T, rho)`: pressure, energies, entropy, heat capacities,
//! speed of sound, pressure derivatives and the fugacity coefficient.
//!
//! Status: planned. Row `STATE-PROPERTIES-FROM-T-RHO` writes this module and its test file
//! `tests/state.rs`, and sets `status: implemented` in `spec/state.yaml`. Nothing else is in
//! this file yet.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). Molar SI units: `t` in K, `rho` in
//! mol/m^3; energies in J/mol; `s`, `cv`, `cp` in J/(mol K); `w` in m/s.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct State<T> { pub p: T, pub z: T, pub u: T, pub h: T, pub s: T, pub a: T, pub g: T,
//!     pub cv: T, pub cp: T, pub w: T, pub dp_drho: T, pub dp_dt: T, pub ln_phi: T }
//! impl<T: Float> State<T> { pub fn to_array(self) -> [T; 13] }   // the fields in this order
//! pub fn state<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T) -> Result<State<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/state.yaml` | `state` | `state (fluid, t, rho, out)`: `to_array()[out]`, out 0 `p` ... 12 `ln_phi` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `t` and `rho` finite and
//! greater than 0 (`crate::error::check_positive`, names `t`, `rho`).
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `i = alpha0`,
//! `r = alphar` (the seed functions), `R = fluid.r`, `M = fluid.molar_mass`:
//!
//! ```text
//! delta = rho / rho_red;  tau = t_red / t;  i = alpha0(&fluid.ideal, delta, tau)?;
//! r = alphar(&fluid.residual, delta, tau)?   (its NoValue passes on)
//! rt = R t;  x1 = delta r.a_d;  x2 = delta delta r.a_dd;  x3 = delta tau r.a_dt
//! dpr = 1 + 2 x1 + x2;  z = 1 + x1
//! dpr <= 0 or z <= 0: Error::NoValue (mechanically unstable, or p <= 0)
//! tat = tau (i.a_t + r.a_t);  ctt = tau tau (i.a_tt + r.a_tt);  y = 1 + x1 - x3
//! w2 = rt / M (dpr - y y / ctt);  w2 <= 0: Error::NoValue
//! ar = i.a + r.a;  cv = -R ctt
//! p = rho rt z;  u = rt tat;  h = rt (z + tat);  s = R (tat - ar);  a = rt ar;  g = rt (ar + z)
//! cp = cv + R (y y / dpr);  w = sqrt(w2);  dp_drho = rt dpr;  dp_dt = rho R y
//! ln_phi = r.a + x1 - ln_1p(x1)
//! each field not finite: Error::NoValue
//! ```
//!
//! `ln_1p(x1)` keeps `ln_phi` accurate near the ideal gas (small `x1`), where `ln(z)` loses
//! the digits.
