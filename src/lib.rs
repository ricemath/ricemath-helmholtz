//! A generic multiparameter Helmholtz equation-of-state engine for pure fluids, for `f32` and
//! `f64`.
//!
//! A fluid is caller data ([`Fluid`]): the reducing values, the ideal-gas part ([`Ideal`]: a
//! logarithm, power and Planck-Einstein terms) and the residual part ([`Residual`]: power
//! (polynomial and exponential), Gaussian bell-shaped and non-analytic terms) of the reduced
//! Helmholtz energy `a / (R T) = alpha0(delta, tau) + alphar(delta, tau)`. The crate ships no
//! fluid coefficients. Release 0.1 holds the derivatives of both parts, the state from
//! `(T, rho)`, the density from `(p, T)`, the saturation state at a given temperature or
//! pressure, the ancillary equations, the virial coefficients and the `(p, T)` flash. Every
//! function is generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`ideal`] and [`residual`] are written. Each other module holds the
//! description of the functions that a row writes; functions are called by their module path,
//! for example `ricemath_helmholtz::residual::alphar`.
//!
//! Units: SI, molar. `T` in K, `rho` in mol/m^3, `p` in Pa, energies in J/mol, entropy and
//! heat capacities in J/(mol K), the speed of sound in m/s (the molar mass in kg/mol).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: the
//! coefficients are borrowed slices. All transcendental math goes through `libm`, so results
//! are the same bits on every platform.
//!
//! Given the crate, these functions and result types are available at the crate root:
//!
//! ```
//! use ricemath_helmholtz::{
//!     alpha0, alphar, state, State, density_pt, saturation_t, Saturation,
//!     saturation_p, SaturationP, ancillary_pressure, virial_b, boyle_temperature,
//!     flash_pt, PtFlash, FlashPhase,
//! };
//! ```
//!
//! ```
//! use ricemath_helmholtz::{PowerTerm, Residual, residual::alphar};
//! // a made-up two-term residual part (no real fluid)
//! let power = [
//!     PowerTerm { n: -1.0_f64, d: 1, t: 1.5, l: 0, gamma: 0.0 },
//!     PowerTerm { n: 0.2, d: 3, t: 0.0, l: 1, gamma: 1.0 },
//! ];
//! let res = Residual { power: &power, gauss: &[], nonanalytic: &[] };
//! let r = alphar(&res, 0.5, 1.2).unwrap();
//! let z = 1.0 + 0.5 * r.a_d; // the compressibility factor at delta = 0.5, tau = 1.2
//! assert!(z > 0.0 && z < 1.0);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod ancillary;
pub mod density;
pub mod flash;
pub mod fluid;
pub mod ideal;
pub mod residual;
pub mod saturation;
pub mod saturation_p;
pub mod state;
pub mod virial;

pub use error::Error;
pub use float::Float;
pub use fluid::{
    AncillaryTerm, Derivs, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, Phase,
    PlanckEinstein, PowerTerm, Residual,
};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use ideal::alpha0;
pub use residual::{alphar, gauss_terms, nonanalytic_terms, power_terms};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
