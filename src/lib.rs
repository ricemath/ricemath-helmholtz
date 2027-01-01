//! A generic multiparameter Helmholtz equation-of-state engine for pure fluids, for `f32` and
//! `f64`.
//!
//! A fluid is caller data ([`Fluid`]): the reducing values, the ideal-gas part ([`Ideal`]: a
//! logarithm, power and Planck-Einstein terms) and the residual part ([`Residual`]: power
//! (polynomial and exponential), Gaussian bell-shaped and non-analytic terms) of the reduced
//! Helmholtz energy `a / (R T) = alpha0(delta, tau) + alphar(delta, tau)`. The crate ships no
//! EOS fluid coefficients. Ordinary-water transport correlations are available in
//! [`mod@water_viscosity`] and [`mod@water_conductivity`], using mass SI units. Release 0.1 holds the derivatives of both parts, the state from
//! `(T, rho)`, the density from `(p, T)`, the saturation state at a given temperature or
//! pressure, the ancillary equations, the virial coefficients and the `(p, T)` flash. Every
//! function is generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! Functions and result types are available at the crate root and through their modules,
//! for example [`alphar`] and [`residual::alphar`]. `PLAN.md` describes the release scope
//! and validation routes.
//!
//! EOS units: SI, molar. `T` in K, `rho` in mol/m^3, `p` in Pa, energies in J/mol, entropy and
//! heat capacities in J/(mol K), the speed of sound in m/s (the molar mass in kg/mol).
//!
//! Measured inputs and outputs in [`uncertain`] use the types shared by the ricemath
//! libraries through `ricemath-core`; see [`uncertain`] for the release 0.2.0 API change.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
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
//!     flash_pt, PtFlash, FlashPhase, power_terms, gauss_terms, nonanalytic_terms,
//!     ancillary_liquid_density, ancillary_vapor_density, virial_c,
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod dual;
mod error;
mod float;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod ancillary;
pub mod batch;
pub mod critical;
pub mod density;
pub mod flash;
pub mod fluid;
pub mod gerg;
pub mod ideal;
pub mod mixture;
pub mod residual;
pub mod saturation;
pub mod saturation_p;
pub mod state;
pub mod uncertain;
pub mod virial;
pub mod water_conductivity;
pub mod water_melting;
pub mod water_viscosity;

pub use error::Error;
pub use float::Float;
pub use fluid::{
    AncillaryTerm, Derivs, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, Phase,
    PlanckEinstein, PowerTerm, Residual,
};
pub use number::{ExactNumber, Fraction};
pub use water_conductivity::{
    WaterConductivityCritical, water_conductivity, water_conductivity_enhanced,
    water_conductivity_enhanced_ratio, water_conductivity_ratio,
};
pub use water_viscosity::{
    water_viscosity, water_viscosity_enhanced, water_viscosity_enhanced_ratio,
    water_viscosity_ratio,
};

pub use ancillary::{
    ancillary_liquid_density, ancillary_liquid_density_ratio, ancillary_pressure,
    ancillary_pressure_ratio, ancillary_vapor_density, ancillary_vapor_density_ratio,
};
pub use density::{density_pt, density_pt_ratio};
pub use flash::{FlashPhase, PtFlash, flash_pt, flash_pt_ratio};
pub use ideal::{alpha0, alpha0_ratio};
pub use residual::{
    alphar, alphar_ratio, gauss_terms, gauss_terms_ratio, nonanalytic_terms,
    nonanalytic_terms_ratio, power_terms, power_terms_ratio,
};
pub use saturation::{Saturation, saturation_t, saturation_t_ratio};
pub use saturation_p::{SaturationP, saturation_p, saturation_p_ratio};
pub use state::{State, state, state_ratio};
pub use virial::{
    boyle_temperature, boyle_temperature_ratio, virial_b, virial_b_ratio, virial_c, virial_c_ratio,
};
pub use water_melting::{
    IceForm, melting_pressure, melting_pressure_ratio, melting_range, sublimation_pressure,
    sublimation_pressure_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

mod numeric_slope;
