//! Thin, stateless C layer: no formulas, allocation, or error record. Codes are
//! kind + 256 * (input position + 1), or kind without a named input.
//! Output changes once on success; at most 64 terms per array, copied to stack buffers.
#![cfg_attr(not(feature = "std"), no_std)]
// Hosted static and dynamic libraries use the host panic runtime even without std math.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use core::ffi::c_char;
use ricemath_helmholtz::{
    AncillaryTerm, Derivs, Error, FlashPhase, Float, Fluid, GaussTerm, Ideal, IdealPower,
    NonAnalyticTerm, Phase, PlanckEinstein, PowerTerm, PtFlash, Residual, Saturation, SaturationP,
    State, boyle_temperature,
    flash::{
        DensityFlash, PxFlash, QualityFlash, flash_ph, flash_pq, flash_ps, flash_tq, flash_trho,
    },
    flash_pt,
    saturation::{SaturationSlopes, Vaporization, saturation_slopes, vaporization},
    saturation_p, saturation_t, state,
    state::{StateDerived, state_derived},
    virial::{joule_thomson_inversion_zero_density, joule_thomson_zero_density, virial_b_dt},
    virial_b, virial_c,
};
use ricemath_helmholtz::{
    WaterConductivityCritical, water_conductivity, water_conductivity_enhanced,
    water_melting::{IceForm, melting_pressure, melting_range, sublimation_pressure},
    water_viscosity, water_viscosity_enhanced,
};
use ricemath_helmholtz::{
    ancillary::{
        ancillary_liquid_density_dt, ancillary_pressure, ancillary_pressure_dt,
        ancillary_vapor_density_dt, surface_tension, surface_tension_dt,
    },
    critical::{
        CriticalPoint, critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal,
    },
    density::spinodal_densities,
    ideal::sinh_cosh_terms,
    residual::{DoubleExpTerm, double_exp_terms},
    saturation_p::{ancillary_temperature, saturation_p_from_ancillary},
};
use ricemath_helmholtz::{
    gerg::GergTerm,
    mixture::{
        Component, DeparturePair, GergPair, LjPair, MixtureAlpha, PureCritical, Reducing,
        departure, mixture_alpha, mixture_alpha_departure, reducing_gerg, reducing_lj,
    },
};

// Core functions return errors and do not panic; the final Rust firmware artifact holds the panic handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
mod number_forms;
pub mod uncertain;
pub use number_forms::*;

/// Exact C input ratio; a zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed, nonzero denominator.
    pub den: i64,
}

fn i64_real(value: i64, field: &'static str, position: usize) -> Result<f64, Fault> {
    ricemath_helmholtz::ExactNumber::to_f64(value).ok_or_else(|| {
        Fault::new(
            RM_HELMHOLTZ_INVALID_INPUT,
            field,
            "integer cannot be represented exactly in double",
        )
        .at(position)
    })
}

fn ratio_real(value: RmRatio, field: &'static str, position: usize) -> Result<f64, Fault> {
    use ricemath_helmholtz::ExactNumber;
    let fraction = (value.num, value.den).to_fraction().ok_or_else(|| {
        Fault::new(
            RM_HELMHOLTZ_INVALID_INPUT,
            field,
            "ratio denominator must be nonzero",
        )
        .at(position)
    })?;
    let integer = fraction.numer();
    if fraction.denom() == 1 {
        let magnitude = integer.unsigned_abs();
        if 128 - magnitude.leading_zeros() > 53 + magnitude.trailing_zeros() {
            return Err(Fault::new(
                RM_HELMHOLTZ_INVALID_INPUT,
                field,
                "integer cannot be represented exactly in double",
            )
            .at(position));
        }
    }
    fraction.to_f64().ok_or_else(|| {
        Fault::new(RM_HELMHOLTZ_NO_VALUE, field, "ratio conversion failed").at(position)
    })
}

macro_rules! codes {
    ($($name:ident = $value:expr => $doc:literal);*) => { $(#[doc = $doc] pub const $name: i32 = $value;)* };
}
codes!(RM_HELMHOLTZ_OK = 0 => "Success.";
    RM_HELMHOLTZ_INVALID_INPUT = 1 => "`Error::InvalidInput`.";
    RM_HELMHOLTZ_NO_VALUE = 2 => "`Error::NoValue`.";
    RM_HELMHOLTZ_NO_CONVERGENCE = 3 => "`Error::NoConvergence`.";
    RM_HELMHOLTZ_NULL_POINTER = 4 => "A required pointer is null.";
    RM_HELMHOLTZ_PANIC = 5 => "A core call panicked.";
    RM_HELMHOLTZ_UNKNOWN_ERROR = 6 => "An error variant unknown to this version.");
/// Maximum number of terms in any one caller array.
pub const RM_HELMHOLTZ_MAX_TERMS: usize = 64;
/// Caller-owned error details, shared by both precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHelmholtzErrorDetail {
    /// The returned status code.
    pub code: i32,
    /// Bits indicating which numeric fields are present.
    pub set: u32,
    /// Expected count, if present.
    pub expected: u64,
    /// Observed count, if present.
    pub found: u64,
    /// Term index, if present.
    pub index: u64,
    /// Expected value, if present.
    pub expected_value: f64,
    /// Observed value, if present.
    pub found_value: f64,
    /// NUL-terminated core field name in UTF-8.
    pub field: [c_char; 32],
    /// NUL-terminated explanation in UTF-8.
    pub reason: [c_char; 128],
}
macro_rules! detail_bits {
    ($($name:ident = $value:expr);*) => { $(
        #[doc = concat!("Presence bit for `", stringify!($name), "`.")]
        pub const $name: u32 = $value;
    )* };
}
detail_bits!(RM_HELMHOLTZ_DETAIL_EXPECTED = 1; RM_HELMHOLTZ_DETAIL_FOUND = 2;
    RM_HELMHOLTZ_DETAIL_INDEX = 4; RM_HELMHOLTZ_DETAIL_EXPECTED_VALUE = 8;
    RM_HELMHOLTZ_DETAIL_FOUND_VALUE = 16);
/// Small error passed between C boundary helpers without stored state.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
impl Fault {
    fn new(code: i32, field: &'static str, reason: &'static str) -> Self {
        Self {
            code,
            field,
            reason,
            expected: None,
            found: None,
        }
    }
    fn at(self, k: usize) -> Self {
        Self {
            code: i32::try_from(k + 1).map_or(self.code & 255, |k| (self.code & 255) + 256 * k),
            ..self
        }
    }
    /// Builds a fully initialized C detail with NUL-terminated UTF-8 texts.
    #[must_use]
    pub fn detail(&self) -> RmHelmholtzErrorDetail {
        let mut d = RmHelmholtzErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(n) = self.expected {
            d.set |= RM_HELMHOLTZ_DETAIL_EXPECTED;
            d.expected = n;
        }
        if let Some(n) = self.found {
            d.set |= RM_HELMHOLTZ_DETAIL_FOUND;
            d.found = n;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut len = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (dst, byte) in out.iter_mut().zip(text.bytes().take(len)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
/// Maps a core error to its status, core field name, and explanation.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault::new(error_code(e, inputs), field, reason)
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault::new(0, "", ""));
    if !detail.is_null() {
        // SAFETY: caller guarantees detail is aligned, writable, and disjoint from other arguments.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}
macro_rules! c_struct {
    ($name:ident from $core:ident { $($f:ident: $ty:ty),* }) => {
        c_struct!($name { $($f: $ty),* });
        impl<T: Float> From<$core<T>> for $name<T> {
            fn from(v: $core<T>) -> Self { Self { $($f: v.$f,)* } }
        }
    };
    ($name:ident { $($f:ident: $ty:ty),* }) => {
        #[doc = concat!("C layout of `", stringify!($name), "`.")]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = concat!("The `", stringify!($f), "` field, in core order.")] pub $f: $ty,)* }
    };
}
macro_rules! term {
    ($name:ident; $core:ident { $($f:ident: $ty:ty),* }) => {
        c_struct!($name { $($f: $ty),* });
        impl<T: Float> From<$name<T>> for $core<T> {
            fn from(v: $name<T>) -> Self { Self { $($f: v.$f,)* } }
        }
    };
}
term!(RmHelmholtzIdealPower; IdealPower { n: T, t: T });
term!(RmHelmholtzPlanckEinstein; PlanckEinstein { v: T, theta: T });
term!(RmHelmholtzPowerTerm; PowerTerm { n: T, d: u32, t: T, l: u32, gamma: T });
term!(RmHelmholtzGaussTerm; GaussTerm { n: T, d: u32, t: T, eta: T, beta: T, gamma: T, epsilon: T });
term!(RmHelmholtzNonAnalyticTerm; NonAnalyticTerm { n: T, a: T, b: T, beta: T, big_a: T, big_b: T, big_c: T, big_d: T });
c_struct!(RmHelmholtzIdeal { a1: T, a2: T, c: T, power: *const RmHelmholtzIdealPower<T>, power_len: usize, planck: *const RmHelmholtzPlanckEinstein<T>, planck_len: usize });
c_struct!(RmHelmholtzResidual { power: *const RmHelmholtzPowerTerm<T>, power_len: usize, gauss: *const RmHelmholtzGaussTerm<T>, gauss_len: usize, nonanalytic: *const RmHelmholtzNonAnalyticTerm<T>, nonanalytic_len: usize });
c_struct!(RmHelmholtzDerivs from Derivs {
    a: T,
    a_d: T,
    a_t: T,
    a_dd: T,
    a_dt: T,
    a_tt: T
});
macro_rules! buffers {
    ($($field:ident: $core:ident { $($f:ident: $value:expr),* });*) => {
        /// Fixed stack storage for all six core term types.
        #[derive(Debug)]
        pub struct RmHelmholtzTerms<T> { $($field: [$core<T>; RM_HELMHOLTZ_MAX_TERMS],)* }
        impl<T: Float> Default for RmHelmholtzTerms<T> { fn default() -> Self { Self::new() } }
        impl<T: Float> RmHelmholtzTerms<T> {
            /// Creates valid zero terms in every buffer entry.
            #[must_use]
            pub fn new() -> Self { Self { $($field: [$core { $($f: $value,)* }; RM_HELMHOLTZ_MAX_TERMS],)* } }
        }
    };
}
buffers!(ancillary: AncillaryTerm { n: T::ZERO, t: T::ONE };
    ideal: IdealPower { n: T::ZERO, t: T::ZERO };
    planck: PlanckEinstein { v: T::ZERO, theta: T::ONE };
    power: PowerTerm { n: T::ZERO, d: 1, t: T::ZERO, l: 0, gamma: T::ZERO };
    gauss: GaussTerm { n: T::ZERO, d: 1, t: T::ZERO, eta: T::ZERO, beta: T::ZERO, gamma: T::ZERO, epsilon: T::ZERO };
    nonanalytic: NonAnalyticTerm { n: T::ZERO, a: T::ONE, b: T::ONE, beta: T::from_f64(0.5), big_a: T::ONE, big_b: T::ONE, big_c: T::ONE, big_d: T::ONE });
unsafe fn copy_terms<'a, C: Copy, R: From<C>>(
    p: *const C,
    len: usize,
    buf: &'a mut [R],
    field: &'static str,
) -> Result<&'a [R], Fault> {
    let filled = buf.get_mut(..len).ok_or_else(|| Fault {
        expected: Some(64),
        found: u64::try_from(len).ok(),
        ..Fault::new(
            RM_HELMHOLTZ_INVALID_INPUT,
            field,
            "the array has more than 64 terms",
        )
    })?;
    if len == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(Fault::new(
            RM_HELMHOLTZ_NULL_POINTER,
            field,
            "the pointer is null",
        ));
    }
    // SAFETY: caller guarantees a readable, aligned array of len entries.
    let src = unsafe { core::slice::from_raw_parts(p, len) };
    for (dst, value) in filled.iter_mut().zip(src) {
        *dst = R::from(*value);
    }
    Ok(filled)
}
macro_rules! builder {
    ($fn:ident, $parts:ident; $input:ident; $core:ident; $($field:ident: $len:ident => $buf:ident: $term:ident),*; $($scalar:ident),*) => {
        /// Copies caller arrays into the fixed buffer.
        /// # Errors
        /// Returns a fault for excessive length or a required null array.
        /// # Safety
        /// Nonempty arrays of at most 64 entries must be aligned, initialized, and readable.
        pub unsafe fn $fn<'a, T: Float>(p: &$input<T>, buf: &'a mut RmHelmholtzTerms<T>) -> Result<$core<'a, T>, Fault> {
            // SAFETY: caller guarantees validity of all nested coefficient arrays.
            unsafe { $parts(p, $(&mut buf.$buf),*) }
        }
        unsafe fn $parts<'a, T: Float>(p: &$input<T>, $($buf: &'a mut [$term<T>]),*) -> Result<$core<'a, T>, Fault> {
            $(// SAFETY: caller guarantees validity of this nested coefficient array.
            let $field = unsafe { copy_terms(p.$field, p.$len, $buf, stringify!($field)) }?;)*
            Ok($core { $($scalar: p.$scalar,)* $($field,)* })
        }
    };
}
builder!(build_ideal, build_ideal_parts; RmHelmholtzIdeal; Ideal; power: power_len => ideal: IdealPower, planck: planck_len => planck: PlanckEinstein; a1, a2, c);
builder!(build_residual, build_residual_parts; RmHelmholtzResidual; Residual; power: power_len => power: PowerTerm, gauss: gauss_len => gauss: GaussTerm, nonanalytic: nonanalytic_len => nonanalytic: NonAnalyticTerm; );
/// Converts core derivatives without changing any bits.
#[must_use]
pub fn derivs_of<T: Float>(d: Derivs<T>) -> RmHelmholtzDerivs<T> {
    d.into()
}
/// Maps a core error to its kind and optional named input position.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|s| s == name)
            .and_then(|k| i32::try_from(k + 1).ok())
            .map_or(1, |k| 1 + 256 * k),
        Error::NoValue { .. } => RM_HELMHOLTZ_NO_VALUE,
        Error::NoConvergence { .. } => RM_HELMHOLTZ_NO_CONVERGENCE,
        _ => RM_HELMHOLTZ_UNKNOWN_ERROR,
    }
}
fn run(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(Fault::new(
            RM_HELMHOLTZ_PANIC,
            "",
            "the library had an internal error",
        )))
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}
macro_rules! export {
    ($name:ident; $t:ty; $input:ident; $build:ident; $core:ident) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core. Output changes only on success.
# Safety
Non-null pointers must be aligned and valid for their declared arrays; out must be writable and must not overlap inputs.
The detail pointer is null, or aligned and valid for one struct write, overlapping no other argument.
Overlap is not checked. Each call in progress must use its own detail struct.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(p: *const $input<$t>, delta: $t, tau: $t, out: *mut RmHelmholtzDerivs<$t>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                if p.is_null() { return Err(Fault::new(4, if stringify!($core) == "alpha0" { "ideal" } else { "residual" }, "the pointer is null").at(0)); }
                if out.is_null() { return Err(Fault::new(4, "out", "the pointer is null").at(3)); }
                // SAFETY: caller guarantees the top-level struct is readable and aligned.
                let p = unsafe { &*p };
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of the nested arrays.
                let model = unsafe { $build(p, &mut buf) }.map_err(|f| f.at(0))?;
                model.check().map_err(|e| fault_of(&e, &[]).at(0))?;
                let d = ricemath_helmholtz::$core(&model, delta, tau).map_err(|e| fault_of(&e, &["model", "delta", "tau", "out"]))?;
                // SAFETY: caller guarantees out is aligned and writable; inputs are no longer used.
                unsafe { out.write(derivs_of(d)); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! export_terms {
    ($name:ident; $t:ty; $input:ident; $field:ident; $core:ident) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core. Output changes only on success.
# Safety
Non-null pointers must be aligned and valid for `terms_len` entries; out must be writable and must not overlap terms.
The detail pointer is null, or aligned and valid for one struct write, overlapping no other argument.
Overlap is not checked. Each call in progress must use its own detail struct.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(terms: *const $input<$t>, terms_len: usize, delta: $t, tau: $t, out: *mut RmHelmholtzDerivs<$t>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                if terms.is_null() { return Err(Fault::new(4, "terms", "the pointer is null").at(0)); }
                if out.is_null() { return Err(Fault::new(4, "out", "the pointer is null").at(4)); }
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of the term array.
                let terms = unsafe { copy_terms(terms, terms_len, &mut buf.$field, "terms") }.map_err(|f| f.at(0))?;
                let mut model = Residual { power: &[], gauss: &[], nonanalytic: &[] };
                model.$field = terms;
                model.check().map_err(|e| fault_of(&e, &[]).at(0))?;
                let d = ricemath_helmholtz::$core(terms, delta, tau).map_err(|e| fault_of(&e, &["terms", "terms_len", "delta", "tau", "out"]))?;
                // SAFETY: caller guarantees out is aligned and writable; inputs are no longer used.
                unsafe { out.write(derivs_of(d)); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
export!(rm_helmholtz_alpha0; f64; RmHelmholtzIdeal; build_ideal; alpha0);
export!(rm_helmholtz_alpha0_f32; f32; RmHelmholtzIdeal; build_ideal; alpha0);
export!(rm_helmholtz_alphar; f64; RmHelmholtzResidual; build_residual; alphar);
export!(rm_helmholtz_alphar_f32; f32; RmHelmholtzResidual; build_residual; alphar);
export_terms!(rm_helmholtz_power_terms; f64; RmHelmholtzPowerTerm; power; power_terms);
export_terms!(rm_helmholtz_power_terms_f32; f32; RmHelmholtzPowerTerm; power; power_terms);
export_terms!(rm_helmholtz_gauss_terms; f64; RmHelmholtzGaussTerm; gauss; gauss_terms);
export_terms!(rm_helmholtz_gauss_terms_f32; f32; RmHelmholtzGaussTerm; gauss; gauss_terms);
export_terms!(rm_helmholtz_nonanalytic_terms; f64; RmHelmholtzNonAnalyticTerm; nonanalytic; nonanalytic_terms);
export_terms!(rm_helmholtz_nonanalytic_terms_f32; f32; RmHelmholtzNonAnalyticTerm; nonanalytic; nonanalytic_terms);
/// Extracts the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns the static NUL-terminated name of the error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_error_kind_name(code: i32) -> *const c_char {
    match rm_helmholtz_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the static NUL-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_version() -> *const c_char {
    static VERSION: [u8; ricemath_helmholtz::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_helmholtz::VERSION.len() + 1];
        let mut input = ricemath_helmholtz::VERSION.as_bytes();
        let mut output: &mut [u8] = &mut bytes;
        while let (Some((src, tail)), Some((dst, rest))) =
            (input.split_first(), output.split_first_mut())
        {
            *dst = *src;
            input = tail;
            output = rest;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

codes!(RM_HELMHOLTZ_PHASE_LIQUID = 0 => "Liquid density root.";
    RM_HELMHOLTZ_PHASE_VAPOR = 1 => "Vapor density root.";
    RM_HELMHOLTZ_PHASE_STABLE = 2 => "Stable density root.";
    RM_HELMHOLTZ_FLASH_LIQUID = 0 => "Liquid flash result.";
    RM_HELMHOLTZ_FLASH_VAPOR = 1 => "Vapor flash result.";
    RM_HELMHOLTZ_FLASH_SUPERCRITICAL = 2 => "Supercritical flash result.");
term!(RmHelmholtzAncillaryTerm; AncillaryTerm { n: T, t: T });
c_struct!(RmHelmholtzFluid { t_red: T, rho_red: T, r: T, molar_mass: T, t_crit: T, p_crit: T, rho_crit: T, rho_max: T, ideal: RmHelmholtzIdeal<T>, residual: RmHelmholtzResidual<T> });
c_struct!(RmHelmholtzState from State { p: T, z: T, u: T, h: T, s: T, a: T, g: T, cv: T, cp: T, w: T, dp_drho: T, dp_dt: T, ln_phi: T });
c_struct!(RmHelmholtzSaturation from Saturation { p: T, rho_l: T, rho_v: T, iterations: u32 });
c_struct!(RmHelmholtzSaturationP from SaturationP { t: T, rho_l: T, rho_v: T, iterations: u32 });
c_struct!(RmHelmholtzFlash { phase: i32, rho: T, state: RmHelmholtzState<T> });
c_struct!(RmHelmholtzStateDerivedValues from StateDerived { kappa_t: T, alpha_p: T, mu_jt: T, kappa_s: T, gamma: T, kappa_isentropic: T });
c_struct!(RmHelmholtzVaporizationValues { sat: RmHelmholtzSaturation<T>, dh: T, ds: T, dp_dt: T });
c_struct!(RmHelmholtzSaturationSlopesValues { vap: RmHelmholtzVaporizationValues<T>, drho_l_dt: T, drho_v_dt: T, dh_l_dt: T, dh_v_dt: T, c_sat_l: T, c_sat_v: T });
c_struct!(RmHelmholtzPxFlash {
    t: T,
    rho: T,
    quality: T
});
c_struct!(RmHelmholtzQualityFlash from QualityFlash { t: T, p: T, rho_l: T, rho_v: T, rho: T, u: T, h: T, s: T });
c_struct!(RmHelmholtzDensityFlash { phase: i32, quality: T, state: RmHelmholtzState<T>, flash: RmHelmholtzQualityFlash<T> });
macro_rules! convert_value {
    ($name:ident; $core:ident; $out:ident; $v:ident; $($field:ident: $value:expr),*) => {
        fn $name<T: Float>($v: $core<T>) -> $out<T> { $out { $($field: $value,)* } }
    };
}
convert_value!(vaporization_of; Vaporization; RmHelmholtzVaporizationValues; v; sat: v.sat.into(), dh: v.dh, ds: v.ds, dp_dt: v.dp_dt);
convert_value!(slopes_of; SaturationSlopes; RmHelmholtzSaturationSlopesValues; v; vap: vaporization_of(v.vap), drho_l_dt: v.drho_l_dt, drho_v_dt: v.drho_v_dt, dh_l_dt: v.dh_l_dt, dh_v_dt: v.dh_v_dt, c_sat_l: v.c_sat_l, c_sat_v: v.c_sat_v);
convert_value!(px_of; PxFlash; RmHelmholtzPxFlash; v; t: v.t, rho: v.rho, quality: v.quality.unwrap_or(T::from_f64(f64::NAN)));
fn density_flash_of<T: Float>(v: DensityFlash<T>) -> Result<RmHelmholtzDensityFlash<T>, Fault> {
    macro_rules! zero {
        ($name:ident; $($field:ident),*) => { $name { $($field: T::ZERO,)* } };
    }
    let state = zero!(RmHelmholtzState; p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi);
    let flash = zero!(RmHelmholtzQualityFlash; t, p, rho_l, rho_v, rho, u, h, s);
    match v {
        DensityFlash::Single(v) => Ok(RmHelmholtzDensityFlash {
            phase: 0,
            quality: T::ZERO,
            state: v.into(),
            flash,
        }),
        DensityFlash::TwoPhase { quality, flash } => Ok(RmHelmholtzDensityFlash {
            phase: 1,
            quality,
            state,
            flash: flash.into(),
        }),
        _ => Err(Fault::new(
            6,
            "",
            "the density flash variant is not known to this version",
        )),
    }
}
/// Copies a caller fluid into borrowed, fixed stack storage.
/// # Errors
/// Returns a fault for excessive lengths or required null coefficient arrays.
/// # Safety
/// Nonempty coefficient arrays must be aligned, initialized, and readable for their lengths.
pub unsafe fn build_fluid<'a, T: Float>(
    p: &RmHelmholtzFluid<T>,
    buf: &'a mut RmHelmholtzTerms<T>,
) -> Result<Fluid<'a, T>, Fault> {
    // SAFETY: caller guarantees validity of the ideal coefficient arrays.
    let ideal = unsafe { build_ideal_parts(&p.ideal, &mut buf.ideal, &mut buf.planck) }?;
    // SAFETY: caller guarantees validity of the residual coefficient arrays.
    let residual = unsafe {
        build_residual_parts(
            &p.residual,
            &mut buf.power,
            &mut buf.gauss,
            &mut buf.nonanalytic,
        )
    }?;
    Ok(Fluid {
        t_red: p.t_red,
        rho_red: p.rho_red,
        r: p.r,
        molar_mass: p.molar_mass,
        t_crit: p.t_crit,
        p_crit: p.p_crit,
        rho_crit: p.rho_crit,
        rho_max: p.rho_max,
        ideal,
        residual,
    })
}
/// Converts a state without changing any bits (Pa, J/mol, J/(mol K), m/s).
#[must_use]
pub fn state_of<T: Float>(s: State<T>) -> RmHelmholtzState<T> {
    s.into()
}
fn flash_of<T: Float>(f: PtFlash<T>) -> Result<RmHelmholtzFlash<T>, Fault> {
    let phase = match f.phase {
        FlashPhase::Liquid => RM_HELMHOLTZ_FLASH_LIQUID,
        FlashPhase::Vapor => RM_HELMHOLTZ_FLASH_VAPOR,
        FlashPhase::Supercritical => RM_HELMHOLTZ_FLASH_SUPERCRITICAL,
        _ => {
            return Err(Fault::new(
                6,
                "",
                "the flash phase is not known to this version",
            ));
        }
    };
    Ok(RmHelmholtzFlash {
        phase,
        rho: f.rho,
        state: state_of(f.state),
    })
}
fn phase_of(phase: i32) -> Result<Phase, Fault> {
    match phase {
        RM_HELMHOLTZ_PHASE_LIQUID => Ok(Phase::Liquid),
        RM_HELMHOLTZ_PHASE_VAPOR => Ok(Phase::Vapor),
        RM_HELMHOLTZ_PHASE_STABLE => Ok(Phase::Stable),
        _ => Err(Fault::new(1, "phase", "the code is not 0, 1 or 2").at(3)),
    }
}
macro_rules! fluid_export {
    ($name:ident; $t:ty; $out:ty; $core:ident; $convert:expr; $($arg:ident: $ty:ty => $field:literal),*) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core. SI molar units: K, mol/m^3, Pa, J/mol, J/(mol K), m/s; virials m^3/mol and m^6/mol^2.
# Safety
Non-null pointers must be aligned and valid; fluid coefficient arrays must be readable for their lengths.
Output must be writable and disjoint from inputs. Detail is null or writable, disjoint from all other arguments, and exclusive to this call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(fluid: *const RmHelmholtzFluid<$t>, $($arg: $ty,)* out: *mut $out, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let inputs = &["fluid", $($field,)* "out"];
            let result = run(|| {
                if fluid.is_null() { return Err(Fault::new(4,"fluid","the pointer is null").at(0)); }
                if out.is_null() { return Err(Fault::new(4,"out","the pointer is null").at(inputs.len()-1)); }
                // SAFETY: caller guarantees a readable, aligned fluid struct.
                let fluid = unsafe { &*fluid };
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of nested arrays.
                let fluid = unsafe { build_fluid(fluid, &mut buf) }.map_err(|f| f.at(0))?;
                fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
                let value = fluid_export!(@call $core; fluid; inputs; $($arg),*)?;
                let value: $out = ($convert)(value)?;
                // SAFETY: caller guarantees aligned, writable output disjoint from inputs.
                unsafe { out.write(value); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result,detail) }
        }
    };
    (@call density_pt; $f:ident; $inputs:ident; $p:ident,$t:ident,$phase:ident) => {
        ricemath_helmholtz::density_pt(&$f,$p,$t,phase_of($phase)?).map_err(|e| fault_of(&e,$inputs))
    };
    (@call $core:ident; $f:ident; $inputs:ident; $($arg:ident),*) => {
        $core(&$f,$($arg),*).map_err(|e| fault_of(&e,$inputs))
    };
}
macro_rules! ancillary_export {
    ($name:ident; $t:ty; $core:ident; $crit:ident) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core; temperatures in K, pressure in Pa, densities in mol/m^3.
# Safety
Non-null pointers must be aligned and valid for their arrays. Output must be writable and disjoint from inputs.
Detail is null or writable, disjoint from all other arguments, and exclusive to this call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(terms: *const RmHelmholtzAncillaryTerm<$t>, terms_len: usize, t_crit: $t, $crit: $t, t: $t, out: *mut $t, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                if terms.is_null() { return Err(Fault::new(4,"terms","the pointer is null").at(0)); }
                if out.is_null() { return Err(Fault::new(4,"out","the pointer is null").at(5)); }
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of the coefficient array.
                let terms = unsafe { copy_terms(terms,terms_len,&mut buf.ancillary,"terms") }.map_err(|f| f.at(0))?;
                if let Err(e @ Error::InvalidInput { .. }) = ricemath_helmholtz::$core(terms,1.0,1.0,0.5) { return Err(fault_of(&e,&[]).at(0)); }
                let value = ricemath_helmholtz::$core(terms,t_crit,$crit,t).map_err(|e| fault_of(&e,&["terms","terms_len","t_crit",stringify!($crit),"t","out"]))?;
                // SAFETY: caller guarantees aligned, writable output disjoint from inputs.
                unsafe { out.write(value); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result,detail) }
        }
    };
}
ancillary_export!(rm_helmholtz_ancillary_pressure; f64; ancillary_pressure; p_crit);
ancillary_export!(rm_helmholtz_ancillary_liquid_density; f64; ancillary_liquid_density; rho_crit);
ancillary_export!(rm_helmholtz_ancillary_vapor_density; f64; ancillary_vapor_density; rho_crit);
fluid_export!(rm_helmholtz_state; f64; RmHelmholtzState<f64>; state; |v| Ok(state_of(v)); t: f64 => "t", rho: f64 => "rho");
fluid_export!(rm_helmholtz_density_pt; f64; f64; density_pt; Ok; p: f64 => "p", t: f64 => "t", phase: i32 => "phase");
fluid_export!(rm_helmholtz_flash_pt; f64; RmHelmholtzFlash<f64>; flash_pt; flash_of; p: f64 => "p", t: f64 => "t");
fluid_export!(rm_helmholtz_saturation_t; f64; RmHelmholtzSaturation<f64>; saturation_t; |v| Ok(RmHelmholtzSaturation::from(v)); t: f64 => "t", rho_l0: f64 => "rho_l0", vapor_start: f64 => "rho_v0");
fluid_export!(rm_helmholtz_saturation_p; f64; RmHelmholtzSaturationP<f64>; saturation_p; |v| Ok(RmHelmholtzSaturationP::from(v)); p: f64 => "p", t0: f64 => "t0", rho_l0: f64 => "rho_l0", vapor_start: f64 => "rho_v0");
fluid_export!(rm_helmholtz_virial_b; f64; f64; virial_b; Ok; t: f64 => "t");
fluid_export!(rm_helmholtz_virial_c; f64; f64; virial_c; Ok; t: f64 => "t");
fluid_export!(rm_helmholtz_boyle_temperature; f64; f64; boyle_temperature; Ok; t_lo: f64 => "t_lo", t_hi: f64 => "t_hi");
ancillary_export!(rm_helmholtz_ancillary_pressure_f32; f32; ancillary_pressure; p_crit);
ancillary_export!(rm_helmholtz_ancillary_liquid_density_f32; f32; ancillary_liquid_density; rho_crit);
ancillary_export!(rm_helmholtz_ancillary_vapor_density_f32; f32; ancillary_vapor_density; rho_crit);
fluid_export!(rm_helmholtz_state_f32; f32; RmHelmholtzState<f32>; state; |v| Ok(state_of(v)); t: f32 => "t", rho: f32 => "rho");
fluid_export!(rm_helmholtz_density_pt_f32; f32; f32; density_pt; Ok; p: f32 => "p", t: f32 => "t", phase: i32 => "phase");
fluid_export!(rm_helmholtz_flash_pt_f32; f32; RmHelmholtzFlash<f32>; flash_pt; flash_of; p: f32 => "p", t: f32 => "t");
fluid_export!(rm_helmholtz_saturation_t_f32; f32; RmHelmholtzSaturation<f32>; saturation_t; |v| Ok(RmHelmholtzSaturation::from(v)); t: f32 => "t", rho_l0: f32 => "rho_l0", vapor_start: f32 => "rho_v0");
fluid_export!(rm_helmholtz_saturation_p_f32; f32; RmHelmholtzSaturationP<f32>; saturation_p; |v| Ok(RmHelmholtzSaturationP::from(v)); p: f32 => "p", t0: f32 => "t0", rho_l0: f32 => "rho_l0", vapor_start: f32 => "rho_v0");
fluid_export!(rm_helmholtz_virial_b_f32; f32; f32; virial_b; Ok; t: f32 => "t");
fluid_export!(rm_helmholtz_virial_c_f32; f32; f32; virial_c; Ok; t: f32 => "t");
fluid_export!(rm_helmholtz_boyle_temperature_f32; f32; f32; boyle_temperature; Ok; t_lo: f32 => "t_lo", t_hi: f32 => "t_hi");

term!(RmHelmholtzDoubleExpTerm; DoubleExpTerm { n: T, d: u32, t: T, ld: u32, gd: T, lt: u32, gt: T });
c_struct!(RmHelmholtzSpinodal { rho_v: T, rho_l: T });
c_struct!(RmHelmholtzCriticalPointValues from CriticalPoint { t: T, rho: T, p: T, iterations: u32 });
// Probe calls validate coefficient fields only; their numerical results are irrelevant.
fn check_fields<T>(result: &Result<T, Error>, k: usize) -> Result<(), Fault> {
    match result {
        Err(e @ Error::InvalidInput { .. }) => Err(fault_of(e, &[]).at(k)),
        _ => Ok(()),
    }
}
macro_rules! extra_export {
    ($name:ident; $t:ty; $out:ty; $core:ident; $convert:expr; $($arg:ident: $ty:ty => $field:literal),*) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core; units follow the corresponding core function.
# Safety
Input pointers must be aligned, initialized and readable for their declared lengths.
Output must be writable and disjoint. Detail is null or writable, disjoint and exclusive to this call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $out, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let inputs = &[$($field,)* "out"];
            let result = run(|| {
                extra_export!(@nulls 0; $($arg: $ty),*);
                if out.is_null() { return Err(Fault::new(4,"out","the pointer is null").at(inputs.len()-1)); }
                // SAFETY: the caller provides valid input storage; nulls were checked above.
                let value = unsafe { extra_export!(@call $core; $t; inputs; $($arg),*) }?;
                let value: $out = ($convert)(value)?;
                // SAFETY: out is writable, aligned and disjoint by the caller contract.
                unsafe { out.write(value); }
                Ok(())
            });
            // SAFETY: detail is null or writable, disjoint and exclusive by the caller contract.
            unsafe { finish(result, detail) }
        }
    };
    (@nulls $k:expr; ) => {};
    (@nulls $k:expr; $arg:ident: $ty:ty $(, $rest:ident: $rty:ty)*) => {
        if extra_export!(@is_null $arg) { return Err(Fault::new(4,stringify!($arg),"the pointer is null").at($k)); }
        extra_export!(@nulls $k + 1; $($rest: $rty),*);
    };
    (@is_null $arg:ident) => { IsNull::null($arg) };
    (@call water_viscosity; $t:ty; $inputs:ident; $temp:ident,$rho:ident) => {
        water_viscosity($temp,$rho).map_err(|e| fault_of(&e,$inputs))
    };
    (@call water_viscosity_enhanced; $t:ty; $inputs:ident; $temp:ident,$rho:ident,$d:ident,$r:ident) => {
        water_viscosity_enhanced($temp,$rho,$d,$r).map_err(|e| fault_of(&e,$inputs))
    };
    (@call water_conductivity; $t:ty; $inputs:ident; $temp:ident,$rho:ident) => {
        water_conductivity($temp,$rho).map_err(|e| fault_of(&e,$inputs))
    };
    (@call water_conductivity_enhanced; $t:ty; $inputs:ident; $temp:ident,$rho:ident,$critical:ident) => {{
        let c = &*$critical;
        let critical = WaterConductivityCritical { cp: c.cp, cv: c.cv, viscosity: c.viscosity,
            drho_dp: c.drho_dp, drho_dp_ref: c.drho_dp_ref };
        water_conductivity_enhanced($temp,$rho,&critical).map_err(|e| {
            match &e {
                Error::InvalidInput { name: "t", .. } => fault_of(&e,&[]).at(0),
                Error::InvalidInput { name: "rho", .. } => fault_of(&e,&[]).at(1),
                Error::InvalidInput { .. } => fault_of(&e,&[]).at(2),
                _ => fault_of(&e,&[]),
            }
        })
    }};
    (@call melting_pressure; $t:ty; $inputs:ident; $ice:ident,$temp:ident) => {
        melting_pressure(ice_of($ice)?,$temp).map_err(|e| fault_of(&e,$inputs))
    };
    (@call melting_range; $t:ty; $inputs:ident; $ice:ident) => {{
        let (lo, hi) = melting_range::<$t>(ice_of($ice)?);
        Ok::<_, Fault>(RmHelmholtzMeltingRangeValues { lo, hi })
    }};
    (@call sublimation_pressure; $t:ty; $inputs:ident; $temp:ident) => {
        sublimation_pressure($temp).map_err(|e| fault_of(&e,$inputs))
    };
    (@call spinodal_densities; $t:ty; $inputs:ident; $fluid:ident, $temp:ident) => {{
        let mut buf = RmHelmholtzTerms::new();
        let fluid = build_fluid(&*$fluid, &mut buf).map_err(|f| f.at(0))?;
        fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
        spinodal_densities(&fluid,$temp).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call sinh_cosh_terms; $t:ty; $inputs:ident; $s:ident,$sl:ident,$c:ident,$cl:ident,$tau:ident) => {{
        let mut b = RmHelmholtzTerms::new();
        let mut other = RmHelmholtzTerms::new();
        let s = copy_terms($s,$sl,&mut b.planck,"sinh").map_err(|f| f.at(0))?;
        let c = copy_terms($c,$cl,&mut other.planck,"cosh").map_err(|f| f.at(2))?;
        check_fields(&sinh_cosh_terms(s,&[],1.0),0)?;
        check_fields(&sinh_cosh_terms(&[],c,1.0),2)?;
        sinh_cosh_terms(s,c,$tau).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call double_exp_terms; $t:ty; $inputs:ident; $p:ident,$len:ident,$d:ident,$tau:ident) => {{
        let zero = DoubleExpTerm { n: 0.0, d: 1, t: 0.0, ld: 1, gd: 1.0, lt: 1, gt: 1.0 };
        let mut b = [zero; RM_HELMHOLTZ_MAX_TERMS];
        let terms = copy_terms($p,$len,&mut b,"terms").map_err(|f| f.at(0))?;
        check_fields(&double_exp_terms(terms,0.5,1.0),0)?;
        double_exp_terms(terms,$d,$tau).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call saturation_p_from_ancillary; $t:ty; $inputs:ident; $f:ident,$p:ident,$pl:ident,$l:ident,$ll:ident,$v:ident,$vl:ident,$min:ident,$target:ident) => {{
        let mut b = RmHelmholtzTerms::new();
        let fluid = build_fluid(&*$f,&mut b).map_err(|f| f.at(0))?;
        fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
        let mut bp = RmHelmholtzTerms::new(); let mut bl = RmHelmholtzTerms::new(); let mut bv = RmHelmholtzTerms::new();
        let p = copy_terms($p,$pl,&mut bp.ancillary,"pressure").map_err(|f| f.at(1))?;
        let l = copy_terms($l,$ll,&mut bl.ancillary,"liquid").map_err(|f| f.at(3))?;
        let v = copy_terms($v,$vl,&mut bv.ancillary,"vapor").map_err(|f| f.at(5))?;
        for (terms,k) in [(p,1),(l,3),(v,5)] {
            check_fields(&ancillary_pressure(terms,1.0,1.0,0.5),k)?;
        }
        saturation_p_from_ancillary(&fluid,p,l,v,$min,$target).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call critical_point; $t:ty; $inputs:ident; $f:ident,$t0:ident,$rho0:ident) => {{
        let mut b = RmHelmholtzTerms::new();
        let fluid = build_fluid(&*$f,&mut b).map_err(|f| f.at(0))?;
        fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
        critical_point(&fluid,$t0,$rho0).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call saturation_t_from_spinodal; $t:ty; $inputs:ident; $f:ident,$temp:ident) => {{
        let mut b = RmHelmholtzTerms::new();
        let fluid = build_fluid(&*$f,&mut b).map_err(|f| f.at(0))?;
        fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
        saturation_t_from_spinodal(&fluid,$temp).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call saturation_t_from_ancillary; $t:ty; $inputs:ident; $f:ident,$l:ident,$ll:ident,$v:ident,$vl:ident,$temp:ident) => {{
        let mut b = RmHelmholtzTerms::new();
        let fluid = build_fluid(&*$f,&mut b).map_err(|f| f.at(0))?;
        fluid.check().map_err(|e| fault_of(&e,&[]).at(0))?;
        let mut bl = RmHelmholtzTerms::new(); let mut bv = RmHelmholtzTerms::new();
        let l = copy_terms($l,$ll,&mut bl.ancillary,"liquid").map_err(|f| f.at(1))?;
        let v = copy_terms($v,$vl,&mut bv.ancillary,"vapor").map_err(|f| f.at(3))?;
        for (terms,k) in [(l,1),(v,3)] {
            check_fields(&ancillary_pressure(terms,1.0,1.0,0.5),k)?;
        }
        saturation_t_from_ancillary(&fluid,l,v,$temp).map_err(|e| fault_of(&e,$inputs))
    }};
    (@call $core:ident; $t:ty; $inputs:ident; $p:ident,$len:ident,$($arg:ident),*) => {{
        let mut b = RmHelmholtzTerms::new();
        let terms = copy_terms($p,$len,&mut b.ancillary,"terms").map_err(|f| f.at(0))?;
        check_fields(&surface_tension(terms,1.0,0.5),0)?;
        $core(terms,$($arg),*).map_err(|e| fault_of(&e,$inputs))
    }};
}
trait IsNull {
    fn null(self) -> bool;
}
impl<T> IsNull for *const T {
    fn null(self) -> bool {
        self.is_null()
    }
}
impl IsNull for f64 {
    fn null(self) -> bool {
        false
    }
}
impl IsNull for f32 {
    fn null(self) -> bool {
        false
    }
}
impl IsNull for usize {
    fn null(self) -> bool {
        false
    }
}
macro_rules! water_export {
    ($name:ident; $t:ty; $out:ty; $core:ident; $convert:expr; $($arg:ident: $ty:ty => $field:literal),*) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core; units follow the corresponding core function.
# Safety
Input pointers must be aligned, initialized and readable for their declared lengths.
Output must be writable and disjoint. Detail is null or writable, disjoint and exclusive to this call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $out, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let inputs = &[$($field,)* "out"];
            let result = run(|| {
                extra_export!(@nulls 0; $($arg: $ty),*);
                if out.is_null() { return Err(Fault::new(4,"out","the pointer is null").at(inputs.len()-1)); }
                let value = extra_export!(@call $core; $t; inputs; $($arg),*)?;
                let value: $out = ($convert)(value)?;
                // SAFETY: out is writable, aligned and disjoint by the caller contract.
                unsafe { out.write(value); }
                Ok(())
            });
            // SAFETY: detail is null or writable, disjoint and exclusive by the caller contract.
            unsafe { finish(result, detail) }
        }
    };
}
// Water transport uses mass SI units, unlike the molar EOS functions.
c_struct!(RmHelmholtzWaterConductivityCritical {
    cp: T,
    cv: T,
    viscosity: T,
    drho_dp: T,
    drho_dp_ref: T
});
c_struct!(RmHelmholtzMeltingRangeValues { lo: T, hi: T });
fn ice_of(ice: i32) -> Result<IceForm, Fault> {
    match ice {
        0 => Ok(IceForm::Ih),
        1 => Ok(IceForm::III),
        2 => Ok(IceForm::V),
        3 => Ok(IceForm::VI),
        4 => Ok(IceForm::VII),
        _ => Err(Fault::new(
            1,
            "ice",
            "must be 0 (Ih), 1 (III), 2 (V), 3 (VI), or 4 (VII)",
        )
        .at(0)),
    }
}
impl IsNull for i32 {
    fn null(self) -> bool {
        false
    }
}
water_export!(rm_helmholtz_water_viscosity; f64; f64; water_viscosity; Ok; t: f64 => "t", rho: f64 => "rho");
water_export!(rm_helmholtz_water_viscosity_enhanced; f64; f64; water_viscosity_enhanced; Ok; t: f64 => "t", rho: f64 => "rho", drho_dp: f64 => "drho_dp", drho_dp_ref: f64 => "drho_dp_ref");
water_export!(rm_helmholtz_water_conductivity; f64; f64; water_conductivity; Ok; t: f64 => "t", rho: f64 => "rho");
extra_export!(rm_helmholtz_water_conductivity_enhanced; f64; f64; water_conductivity_enhanced; Ok; t: f64 => "t", rho: f64 => "rho", critical: *const RmHelmholtzWaterConductivityCritical<f64> => "critical");
water_export!(rm_helmholtz_melting_pressure; f64; f64; melting_pressure; Ok; ice: i32 => "ice", t: f64 => "t");
water_export!(rm_helmholtz_melting_range; f64; RmHelmholtzMeltingRangeValues<f64>; melting_range; Ok; ice: i32 => "ice");
water_export!(rm_helmholtz_sublimation_pressure; f64; f64; sublimation_pressure; Ok; t: f64 => "t");
water_export!(rm_helmholtz_water_viscosity_f32; f32; f32; water_viscosity; Ok; t: f32 => "t", rho: f32 => "rho");
water_export!(rm_helmholtz_water_viscosity_enhanced_f32; f32; f32; water_viscosity_enhanced; Ok; t: f32 => "t", rho: f32 => "rho", drho_dp: f32 => "drho_dp", drho_dp_ref: f32 => "drho_dp_ref");
water_export!(rm_helmholtz_water_conductivity_f32; f32; f32; water_conductivity; Ok; t: f32 => "t", rho: f32 => "rho");
extra_export!(rm_helmholtz_water_conductivity_enhanced_f32; f32; f32; water_conductivity_enhanced; Ok; t: f32 => "t", rho: f32 => "rho", critical: *const RmHelmholtzWaterConductivityCritical<f32> => "critical");
water_export!(rm_helmholtz_melting_pressure_f32; f32; f32; melting_pressure; Ok; ice: i32 => "ice", t: f32 => "t");
water_export!(rm_helmholtz_melting_range_f32; f32; RmHelmholtzMeltingRangeValues<f32>; melting_range; Ok; ice: i32 => "ice");
water_export!(rm_helmholtz_sublimation_pressure_f32; f32; f32; sublimation_pressure; Ok; t: f32 => "t");
extra_export!(rm_helmholtz_surface_tension; f64; f64; surface_tension; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", t: f64 => "t");
extra_export!(rm_helmholtz_surface_tension_dt; f64; f64; surface_tension_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", t: f64 => "t");
extra_export!(rm_helmholtz_ancillary_pressure_dt; f64; f64; ancillary_pressure_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", p_crit: f64 => "p_crit", t: f64 => "t");
extra_export!(rm_helmholtz_ancillary_liquid_density_dt; f64; f64; ancillary_liquid_density_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", rho_crit: f64 => "rho_crit", t: f64 => "t");
extra_export!(rm_helmholtz_ancillary_vapor_density_dt; f64; f64; ancillary_vapor_density_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", rho_crit: f64 => "rho_crit", t: f64 => "t");
extra_export!(rm_helmholtz_ancillary_temperature; f64; f64; ancillary_temperature; Ok; terms: *const RmHelmholtzAncillaryTerm<f64> => "terms", terms_len: usize => "terms_len", t_crit: f64 => "t_crit", p_crit: f64 => "p_crit", t_min: f64 => "t_min", p: f64 => "p");
extra_export!(rm_helmholtz_sinh_cosh_terms; f64; RmHelmholtzDerivs<f64>; sinh_cosh_terms; |v| Ok(derivs_of(v)); sinh: *const RmHelmholtzPlanckEinstein<f64> => "sinh", sinh_len: usize => "sinh_len", cosh: *const RmHelmholtzPlanckEinstein<f64> => "cosh", cosh_len: usize => "cosh_len", tau: f64 => "tau");
extra_export!(rm_helmholtz_double_exp_terms; f64; RmHelmholtzDerivs<f64>; double_exp_terms; |v| Ok(derivs_of(v)); terms: *const RmHelmholtzDoubleExpTerm<f64> => "terms", terms_len: usize => "terms_len", delta: f64 => "delta", tau: f64 => "tau");
extra_export!(rm_helmholtz_spinodal_densities; f64; RmHelmholtzSpinodal<f64>; spinodal_densities; |[rho_v, rho_l]: [_; 2]| Ok(RmHelmholtzSpinodal { rho_v, rho_l }); fluid: *const RmHelmholtzFluid<f64> => "fluid", t: f64 => "t");
extra_export!(rm_helmholtz_saturation_p_from_ancillary; f64; RmHelmholtzSaturationP<f64>; saturation_p_from_ancillary; |v| Ok(RmHelmholtzSaturationP::from(v)); fluid: *const RmHelmholtzFluid<f64> => "fluid", pressure: *const RmHelmholtzAncillaryTerm<f64> => "pressure", pressure_len: usize => "pressure_len", liquid: *const RmHelmholtzAncillaryTerm<f64> => "liquid", liquid_len: usize => "liquid_len", vapor: *const RmHelmholtzAncillaryTerm<f64> => "vapor", vapor_len: usize => "vapor_len", t_min: f64 => "t_min", p: f64 => "p");
extra_export!(rm_helmholtz_surface_tension_f32; f32; f32; surface_tension; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", t: f32 => "t");
extra_export!(rm_helmholtz_surface_tension_dt_f32; f32; f32; surface_tension_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", t: f32 => "t");
extra_export!(rm_helmholtz_ancillary_pressure_dt_f32; f32; f32; ancillary_pressure_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", p_crit: f32 => "p_crit", t: f32 => "t");
extra_export!(rm_helmholtz_ancillary_liquid_density_dt_f32; f32; f32; ancillary_liquid_density_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", rho_crit: f32 => "rho_crit", t: f32 => "t");
extra_export!(rm_helmholtz_ancillary_vapor_density_dt_f32; f32; f32; ancillary_vapor_density_dt; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", rho_crit: f32 => "rho_crit", t: f32 => "t");
extra_export!(rm_helmholtz_ancillary_temperature_f32; f32; f32; ancillary_temperature; Ok; terms: *const RmHelmholtzAncillaryTerm<f32> => "terms", terms_len: usize => "terms_len", t_crit: f32 => "t_crit", p_crit: f32 => "p_crit", t_min: f32 => "t_min", p: f32 => "p");
extra_export!(rm_helmholtz_sinh_cosh_terms_f32; f32; RmHelmholtzDerivs<f32>; sinh_cosh_terms; |v| Ok(derivs_of(v)); sinh: *const RmHelmholtzPlanckEinstein<f32> => "sinh", sinh_len: usize => "sinh_len", cosh: *const RmHelmholtzPlanckEinstein<f32> => "cosh", cosh_len: usize => "cosh_len", tau: f32 => "tau");
extra_export!(rm_helmholtz_double_exp_terms_f32; f32; RmHelmholtzDerivs<f32>; double_exp_terms; |v| Ok(derivs_of(v)); terms: *const RmHelmholtzDoubleExpTerm<f32> => "terms", terms_len: usize => "terms_len", delta: f32 => "delta", tau: f32 => "tau");
extra_export!(rm_helmholtz_spinodal_densities_f32; f32; RmHelmholtzSpinodal<f32>; spinodal_densities; |[rho_v, rho_l]: [_; 2]| Ok(RmHelmholtzSpinodal { rho_v, rho_l }); fluid: *const RmHelmholtzFluid<f32> => "fluid", t: f32 => "t");
extra_export!(rm_helmholtz_saturation_p_from_ancillary_f32; f32; RmHelmholtzSaturationP<f32>; saturation_p_from_ancillary; |v| Ok(RmHelmholtzSaturationP::from(v)); fluid: *const RmHelmholtzFluid<f32> => "fluid", pressure: *const RmHelmholtzAncillaryTerm<f32> => "pressure", pressure_len: usize => "pressure_len", liquid: *const RmHelmholtzAncillaryTerm<f32> => "liquid", liquid_len: usize => "liquid_len", vapor: *const RmHelmholtzAncillaryTerm<f32> => "vapor", vapor_len: usize => "vapor_len", t_min: f32 => "t_min", p: f32 => "p");
extra_export!(rm_helmholtz_critical_point; f64; RmHelmholtzCriticalPointValues<f64>; critical_point; |v| Ok(RmHelmholtzCriticalPointValues::from(v)); fluid: *const RmHelmholtzFluid<f64> => "fluid", t0: f64 => "t0", rho0: f64 => "rho0");
extra_export!(rm_helmholtz_saturation_t_from_ancillary; f64; RmHelmholtzSaturation<f64>; saturation_t_from_ancillary; |v| Ok(RmHelmholtzSaturation::from(v)); fluid: *const RmHelmholtzFluid<f64> => "fluid", liquid: *const RmHelmholtzAncillaryTerm<f64> => "liquid", liquid_len: usize => "liquid_len", vapor: *const RmHelmholtzAncillaryTerm<f64> => "vapor", vapor_len: usize => "vapor_len", t: f64 => "t");
extra_export!(rm_helmholtz_saturation_t_from_spinodal; f64; RmHelmholtzSaturation<f64>; saturation_t_from_spinodal; |v| Ok(RmHelmholtzSaturation::from(v)); fluid: *const RmHelmholtzFluid<f64> => "fluid", t: f64 => "t");
extra_export!(rm_helmholtz_critical_point_f32; f32; RmHelmholtzCriticalPointValues<f32>; critical_point; |v| Ok(RmHelmholtzCriticalPointValues::from(v)); fluid: *const RmHelmholtzFluid<f32> => "fluid", t0: f32 => "t0", rho0: f32 => "rho0");
extra_export!(rm_helmholtz_saturation_t_from_ancillary_f32; f32; RmHelmholtzSaturation<f32>; saturation_t_from_ancillary; |v| Ok(RmHelmholtzSaturation::from(v)); fluid: *const RmHelmholtzFluid<f32> => "fluid", liquid: *const RmHelmholtzAncillaryTerm<f32> => "liquid", liquid_len: usize => "liquid_len", vapor: *const RmHelmholtzAncillaryTerm<f32> => "vapor", vapor_len: usize => "vapor_len", t: f32 => "t");
extra_export!(rm_helmholtz_saturation_t_from_spinodal_f32; f32; RmHelmholtzSaturation<f32>; saturation_t_from_spinodal; |v| Ok(RmHelmholtzSaturation::from(v)); fluid: *const RmHelmholtzFluid<f32> => "fluid", t: f32 => "t");

fluid_export!(rm_helmholtz_state_derived; f64; RmHelmholtzStateDerivedValues<f64>; state_derived; |v| Ok(RmHelmholtzStateDerivedValues::from(v)); t: f64 => "t", rho: f64 => "rho");
fluid_export!(rm_helmholtz_vaporization; f64; RmHelmholtzVaporizationValues<f64>; vaporization; |v| Ok(vaporization_of(v)); t: f64 => "t", rho_l0: f64 => "rho_l0", rho_v0: f64 => "rho_v0");
fluid_export!(rm_helmholtz_saturation_slopes; f64; RmHelmholtzSaturationSlopesValues<f64>; saturation_slopes; |v| Ok(slopes_of(v)); t: f64 => "t", liquid0: f64 => "rho_l0", vapor0: f64 => "rho_v0");
fluid_export!(rm_helmholtz_flash_ph; f64; RmHelmholtzPxFlash<f64>; flash_ph; |v| Ok(px_of(v)); p: f64 => "p", h: f64 => "h", t_lo: f64 => "t_lo", t_hi: f64 => "t_hi");
fluid_export!(rm_helmholtz_flash_ps; f64; RmHelmholtzPxFlash<f64>; flash_ps; |v| Ok(px_of(v)); p: f64 => "p", s: f64 => "s", t_lo: f64 => "t_lo", t_hi: f64 => "t_hi");
fluid_export!(rm_helmholtz_flash_tq; f64; RmHelmholtzQualityFlash<f64>; flash_tq; |v| Ok(RmHelmholtzQualityFlash::from(v)); t: f64 => "t", quality: f64 => "quality", rho_l0: f64 => "rho_l0", vapor_start: f64 => "rho_v0");
fluid_export!(rm_helmholtz_flash_pq; f64; RmHelmholtzQualityFlash<f64>; flash_pq; |v| Ok(RmHelmholtzQualityFlash::from(v)); p: f64 => "p", quality: f64 => "quality", t0: f64 => "t0", rho_l0: f64 => "rho_l0", vapor_start: f64 => "rho_v0");
fluid_export!(rm_helmholtz_flash_trho; f64; RmHelmholtzDensityFlash<f64>; flash_trho; density_flash_of; t: f64 => "t", rho: f64 => "rho", rho_l0: f64 => "rho_l0", vapor_start: f64 => "rho_v0");
fluid_export!(rm_helmholtz_virial_b_dt; f64; f64; virial_b_dt; Ok; t: f64 => "t");
fluid_export!(rm_helmholtz_joule_thomson_zero_density; f64; f64; joule_thomson_zero_density; Ok; t: f64 => "t");
fluid_export!(rm_helmholtz_joule_thomson_inversion_zero_density; f64; f64; joule_thomson_inversion_zero_density; Ok; t_lo: f64 => "t_lo", t_hi: f64 => "t_hi");
fluid_export!(rm_helmholtz_state_derived_f32; f32; RmHelmholtzStateDerivedValues<f32>; state_derived; |v| Ok(RmHelmholtzStateDerivedValues::from(v)); t: f32 => "t", rho: f32 => "rho");
fluid_export!(rm_helmholtz_vaporization_f32; f32; RmHelmholtzVaporizationValues<f32>; vaporization; |v| Ok(vaporization_of(v)); t: f32 => "t", rho_l0: f32 => "rho_l0", rho_v0: f32 => "rho_v0");
fluid_export!(rm_helmholtz_saturation_slopes_f32; f32; RmHelmholtzSaturationSlopesValues<f32>; saturation_slopes; |v| Ok(slopes_of(v)); t: f32 => "t", liquid0: f32 => "rho_l0", vapor0: f32 => "rho_v0");
fluid_export!(rm_helmholtz_flash_ph_f32; f32; RmHelmholtzPxFlash<f32>; flash_ph; |v| Ok(px_of(v)); p: f32 => "p", h: f32 => "h", t_lo: f32 => "t_lo", t_hi: f32 => "t_hi");
fluid_export!(rm_helmholtz_flash_ps_f32; f32; RmHelmholtzPxFlash<f32>; flash_ps; |v| Ok(px_of(v)); p: f32 => "p", s: f32 => "s", t_lo: f32 => "t_lo", t_hi: f32 => "t_hi");
fluid_export!(rm_helmholtz_flash_tq_f32; f32; RmHelmholtzQualityFlash<f32>; flash_tq; |v| Ok(RmHelmholtzQualityFlash::from(v)); t: f32 => "t", quality: f32 => "quality", rho_l0: f32 => "rho_l0", vapor_start: f32 => "rho_v0");
fluid_export!(rm_helmholtz_flash_pq_f32; f32; RmHelmholtzQualityFlash<f32>; flash_pq; |v| Ok(RmHelmholtzQualityFlash::from(v)); p: f32 => "p", quality: f32 => "quality", t0: f32 => "t0", rho_l0: f32 => "rho_l0", vapor_start: f32 => "rho_v0");
fluid_export!(rm_helmholtz_flash_trho_f32; f32; RmHelmholtzDensityFlash<f32>; flash_trho; density_flash_of; t: f32 => "t", rho: f32 => "rho", rho_l0: f32 => "rho_l0", vapor_start: f32 => "rho_v0");
fluid_export!(rm_helmholtz_virial_b_dt_f32; f32; f32; virial_b_dt; Ok; t: f32 => "t");
fluid_export!(rm_helmholtz_joule_thomson_zero_density_f32; f32; f32; joule_thomson_zero_density; Ok; t: f32 => "t");
fluid_export!(rm_helmholtz_joule_thomson_inversion_zero_density_f32; f32; f32; joule_thomson_inversion_zero_density; Ok; t_lo: f32 => "t_lo", t_hi: f32 => "t_hi");

/// Maximum number of components of a mixture; binary pairs are at most `n (n - 1) / 2`.
pub const RM_HELMHOLTZ_MAX_COMPONENTS: usize = 8;
const MAX_PAIRS: usize = RM_HELMHOLTZ_MAX_COMPONENTS * (RM_HELMHOLTZ_MAX_COMPONENTS - 1) / 2;
term!(RmHelmholtzGergTerm; GergTerm { n: T, d: u32, t: T, eta: T, epsilon: T, beta: T, gamma: T });
term!(RmHelmholtzPureCritical; PureCritical { t_c: T, rho_c: T });
term!(RmHelmholtzGergPair; GergPair { beta_t: T, gamma_t: T, beta_v: T, gamma_v: T });
term!(RmHelmholtzLjPair; LjPair { zeta_t: T, zeta_v: T });
term!(RmHelmholtzReducing; Reducing { t_r: T, rho_r: T });
c_struct!(RmHelmholtzComponent { critical: RmHelmholtzPureCritical<T>, ideal: RmHelmholtzIdeal<T>, residual: RmHelmholtzResidual<T> });
c_struct!(RmHelmholtzDeparturePair { f: T, power: *const RmHelmholtzPowerTerm<T>, power_len: usize, gerg: *const RmHelmholtzGergTerm<T>, gerg_len: usize });
c_struct!(RmHelmholtzMixtureValues { ideal: RmHelmholtzDerivs<T>, residual: RmHelmholtzDerivs<T> });
impl<T: Float> From<Reducing<T>> for RmHelmholtzReducing<T> {
    fn from(v: Reducing<T>) -> Self {
        Self {
            t_r: v.t_r,
            rho_r: v.rho_r,
        }
    }
}
impl<T: Float> From<MixtureAlpha<T>> for RmHelmholtzMixtureValues<T> {
    fn from(v: MixtureAlpha<T>) -> Self {
        Self {
            ideal: v.ideal.into(),
            residual: v.residual.into(),
        }
    }
}
fn null(field: &'static str, k: usize) -> Fault {
    Fault::new(RM_HELMHOLTZ_NULL_POINTER, field, "the pointer is null").at(k)
}
/// Borrows a caller array of at most `max` entries; `k` is the C argument position.
unsafe fn list<'a, C>(
    p: *const C,
    len: usize,
    max: usize,
    field: &'static str,
    k: usize,
) -> Result<&'a [C], Fault> {
    if len > max {
        return Err(Fault {
            expected: u64::try_from(max).ok(),
            found: u64::try_from(len).ok(),
            ..Fault::new(RM_HELMHOLTZ_INVALID_INPUT, field, "the array is too long")
        }
        .at(k));
    }
    if len == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(null(field, k));
    }
    // SAFETY: caller guarantees a readable, aligned array of len entries.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}
/// Copies a caller array of structs into `buf`, which also sets the longest accepted length.
unsafe fn copy_list<'a, C: Copy, R: From<C>>(
    p: *const C,
    len: usize,
    buf: &'a mut [R],
    field: &'static str,
    k: usize,
) -> Result<&'a [R], Fault> {
    // SAFETY: caller guarantees a readable, aligned array of len entries.
    let src = unsafe { list(p, len, buf.len(), field, k) }?;
    for (dst, value) in buf.iter_mut().zip(src) {
        *dst = R::from(*value);
    }
    buf.get(..len).ok_or_else(|| null(field, k))
}
unsafe fn write_list<T>(out: *mut T, src: &[T]) {
    // SAFETY: caller guarantees out is writable for src.len() entries and disjoint from src.
    unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), out, src.len()) }
}
struct PairBuffers<T> {
    power: [PowerTerm<T>; RM_HELMHOLTZ_MAX_TERMS],
    gerg: [GergTerm<T>; RM_HELMHOLTZ_MAX_TERMS],
}
impl<T: Float> PairBuffers<T> {
    fn new() -> Self {
        let z = T::ZERO;
        Self {
            power: [PowerTerm {
                n: z,
                d: 1,
                t: z,
                l: 0,
                gamma: z,
            }; RM_HELMHOLTZ_MAX_TERMS],
            #[rustfmt::skip]
            gerg: [GergTerm { n: z, d: 1, t: z, eta: z, epsilon: z, beta: z, gamma: z }; RM_HELMHOLTZ_MAX_TERMS],
        }
    }
}
/// Copies the departure pairs; `k` is the C argument position of the pair array.
unsafe fn build_pairs<'a, T: Float>(
    p: *const RmHelmholtzDeparturePair<T>,
    len: usize,
    buffers: &'a mut [PairBuffers<T>; MAX_PAIRS],
    out: &mut [DeparturePair<'a, T>; MAX_PAIRS],
    k: usize,
) -> Result<(), Fault> {
    // SAFETY: caller guarantees a readable, aligned array of len pairs.
    let src = unsafe { list(p, len, MAX_PAIRS, "pairs", k) }?;
    for ((pair, buf), dst) in src.iter().zip(buffers.iter_mut()).zip(out.iter_mut()) {
        // SAFETY: caller guarantees validity of the nested term arrays.
        let power = unsafe { copy_terms(pair.power, pair.power_len, &mut buf.power, "power") }
            .map_err(|f| f.at(k))?;
        // SAFETY: as above.
        let gerg = unsafe { copy_terms(pair.gerg, pair.gerg_len, &mut buf.gerg, "gerg") }
            .map_err(|f| f.at(k))?;
        *dst = DeparturePair {
            f: pair.f,
            power,
            gerg,
        };
    }
    Ok(())
}
macro_rules! reducing_export {
    ($name:ident; $t:ty; $pair:ident; $core:ident; $zero:expr) => {
        #[doc = concat!("Reducing values and their composition derivatives through the core. Outputs change only on success.
# Safety
`x`, `pure`, `dt_dx` and `drho_dx` hold `n` entries and `pairs` holds `pairs_len`; non-null pointers are aligned and valid,
outputs are writable and disjoint from the inputs. The detail pointer is null or valid for one struct write.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, pure: *const RmHelmholtzPureCritical<$t>, n: usize, pairs: *const $pair<$t>, pairs_len: usize, dt_dx: *mut $t, drho_dx: *mut $t, out: *mut RmHelmholtzReducing<$t>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                if dt_dx.is_null() { return Err(null("dt_dx", 5)); }
                if drho_dx.is_null() { return Err(null("drho_dx", 6)); }
                if out.is_null() { return Err(null("out", 7)); }
                let mut pure_buf = [PureCritical { t_c: 0.0, rho_c: 0.0 }; RM_HELMHOLTZ_MAX_COMPONENTS];
                let mut pair_buf = [$zero; MAX_PAIRS];
                // SAFETY: caller guarantees validity of the three input arrays.
                let (x, pure, pairs) = unsafe {(
                    list(x, n, RM_HELMHOLTZ_MAX_COMPONENTS, "x", 0)?,
                    copy_list(pure, n, &mut pure_buf, "pure", 1)?,
                    copy_list(pairs, pairs_len, &mut pair_buf, "pairs", 3)?,
                )};
                let (mut dt, mut drho) = ([0.0; RM_HELMHOLTZ_MAX_COMPONENTS], [0.0; RM_HELMHOLTZ_MAX_COMPONENTS]);
                let (Some(dt), Some(drho)) = (dt.get_mut(..n), drho.get_mut(..n)) else { return Err(null("x", 0)); };
                let r = $core(x, pure, pairs, dt, drho).map_err(|e| fault_of(&e, &["x", "pure", "n", "pairs", "pairs_len", "dt_dx", "drho_dx", "out"]))?;
                // SAFETY: caller guarantees the outputs are writable for n entries and one struct.
                unsafe { write_list(dt_dx, dt); write_list(drho_dx, drho); out.write(r.into()); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! departure_export {
    ($name:ident; $t:ty) => {
        #[doc = concat!("Departure energy and its composition derivatives through the core. Outputs change only on success.
# Safety
`x` and `dx` hold `n` entries and `pairs` holds `pairs_len` with valid nested arrays; non-null pointers are aligned and valid,
outputs are writable and disjoint from the inputs. The detail pointer is null or valid for one struct write.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, n: usize, pairs: *const RmHelmholtzDeparturePair<$t>, pairs_len: usize, delta: $t, tau: $t, dx: *mut $t, out: *mut RmHelmholtzDerivs<$t>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                if dx.is_null() { return Err(null("dx", 6)); }
                if out.is_null() { return Err(null("out", 7)); }
                let mut buffers = core::array::from_fn(|_| PairBuffers::<$t>::new());
                let mut built = [DeparturePair { f: 0.0, power: &[], gerg: &[] }; MAX_PAIRS];
                // SAFETY: caller guarantees validity of x, the pairs and their term arrays.
                let x = unsafe { list(x, n, RM_HELMHOLTZ_MAX_COMPONENTS, "x", 0) }?;
                // SAFETY: as above.
                unsafe { build_pairs(pairs, pairs_len, &mut buffers, &mut built, 2) }?;
                let pairs = built.get(..pairs_len).unwrap_or(&[]);
                let mut slopes = [0.0; RM_HELMHOLTZ_MAX_COMPONENTS];
                let Some(slopes) = slopes.get_mut(..n) else { return Err(null("x", 0)); };
                let d = departure(x, pairs, delta, tau, slopes).map_err(|e| fault_of(&e, &["x", "n", "pairs", "pairs_len", "delta", "tau", "dx", "out"]))?;
                // SAFETY: caller guarantees the outputs are writable for n entries and one struct.
                unsafe { write_list(dx, slopes); out.write(derivs_of(d)); }
                Ok(())
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
/// Caller pointers and point of a mixture call, shared by the two mixture functions.
struct MixtureCall<T> {
    x: *const T,
    components: *const RmHelmholtzComponent<T>,
    n: usize,
    reducing: *const RmHelmholtzReducing<T>,
    delta: T,
    tau: T,
    ideal_dx: *mut T,
    residual_dx: *mut T,
    out: *mut RmHelmholtzMixtureValues<T>,
}
/// A component with no terms, to fill the unused entries.
fn no_component<'a, T: Float>() -> Component<'a, T> {
    let z = T::ZERO;
    Component {
        critical: PureCritical { t_c: z, rho_c: z },
        ideal: Ideal {
            a1: z,
            a2: z,
            c: z,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &[],
            gauss: &[],
            nonanalytic: &[],
        },
    }
}
/// Copies the components; the component array is the C argument at position 1.
unsafe fn build_components<'a, T: Float>(
    src: &[RmHelmholtzComponent<T>],
    buffers: &'a mut [RmHelmholtzTerms<T>; RM_HELMHOLTZ_MAX_COMPONENTS],
    out: &mut [Component<'a, T>; RM_HELMHOLTZ_MAX_COMPONENTS],
) -> Result<(), Fault> {
    for ((c, buf), dst) in src.iter().zip(buffers.iter_mut()).zip(out.iter_mut()) {
        // SAFETY: caller guarantees validity of the nested ideal arrays.
        let ideal = unsafe { build_ideal_parts(&c.ideal, &mut buf.ideal, &mut buf.planck) }
            .map_err(|f| f.at(1))?;
        // SAFETY: caller guarantees validity of the nested residual arrays.
        let residual = unsafe {
            build_residual_parts(
                &c.residual,
                &mut buf.power,
                &mut buf.gauss,
                &mut buf.nonanalytic,
            )
        }
        .map_err(|f| f.at(1))?;
        *dst = Component {
            critical: c.critical.into(),
            ideal,
            residual,
        };
    }
    Ok(())
}
/// Checks the non-array caller pointers of a mixture call before entering the large stack frame.
fn check_mixture_ptrs<T>(call: &MixtureCall<T>) -> Result<(), Fault> {
    if call.reducing.is_null() {
        return Err(null("reducing", 3));
    }
    if call.ideal_dx.is_null() {
        return Err(null("ideal_dx", 6));
    }
    if call.residual_dx.is_null() {
        return Err(null("residual_dx", 7));
    }
    if call.out.is_null() {
        return Err(null("out", 8));
    }
    Ok(())
}
macro_rules! mixture_body {
    ($name:ident; $t:ty) => {
        /// Evaluates the mixture energy; `pairs` adds the departure term.
        #[inline(never)]
        unsafe fn $name(
            call: MixtureCall<$t>,
            pairs: Option<&[DeparturePair<'_, $t>]>,
        ) -> Result<(), Fault> {
            let MixtureCall {
                x,
                components,
                n,
                reducing,
                delta,
                tau,
                ideal_dx,
                residual_dx,
                out,
            } = call;
            // SAFETY: caller guarantees validity of both arrays.
            let (x, src) = unsafe {
                (
                    list(x, n, RM_HELMHOLTZ_MAX_COMPONENTS, "x", 0)?,
                    list(components, n, RM_HELMHOLTZ_MAX_COMPONENTS, "components", 1)?,
                )
            };
            let mut buffers: [RmHelmholtzTerms<$t>; RM_HELMHOLTZ_MAX_COMPONENTS] =
                core::array::from_fn(|_| RmHelmholtzTerms::new());
            let mut built = [no_component(); RM_HELMHOLTZ_MAX_COMPONENTS];
            // SAFETY: caller guarantees validity of the nested arrays.
            unsafe { build_components(src, &mut buffers, &mut built) }?;
            let built = built.get(..n).unwrap_or(&[]);
            let (mut a, mut b) = (
                [0.0; RM_HELMHOLTZ_MAX_COMPONENTS],
                [0.0; RM_HELMHOLTZ_MAX_COMPONENTS],
            );
            let (Some(a), Some(b)) = (a.get_mut(..n), b.get_mut(..n)) else {
                return Err(null("x", 0));
            };
            // SAFETY: reducing is nonnull; caller guarantees it is readable and aligned.
            let reducing = Reducing::from(unsafe { *reducing });
            let names = [
                "x",
                "components",
                "n",
                "reducing",
                "delta",
                "tau",
                "ideal_dx",
                "residual_dx",
                "out",
            ];
            let m = match pairs {
                None => mixture_alpha(x, built, reducing, delta, tau, a, b),
                Some(p) => mixture_alpha_departure(x, built, reducing, p, delta, tau, a, b),
            }
            .map_err(|e| fault_of(&e, &names))?;
            // SAFETY: caller guarantees the outputs are writable for n entries and one struct.
            unsafe {
                write_list(ideal_dx, a);
                write_list(residual_dx, b);
                out.write(m.into());
            }
            Ok(())
        }
    };
}
mixture_body!(mixture_f64; f64);
mixture_body!(mixture_f32; f32);
macro_rules! mixture_export {
    ($name:ident; $t:ty; $body:ident) => {
        #[doc = concat!("Mixture Helmholtz energy without departure through the core. Outputs change only on success.
# Safety
`x`, `components`, `ideal_dx` and `residual_dx` hold `n` entries with valid nested arrays; non-null pointers are aligned
and valid, outputs are writable and disjoint from the inputs. The detail pointer is null or valid for one struct write.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, components: *const RmHelmholtzComponent<$t>, n: usize, reducing: *const RmHelmholtzReducing<$t>, delta: $t, tau: $t, ideal_dx: *mut $t, residual_dx: *mut $t, out: *mut RmHelmholtzMixtureValues<$t>, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                let call = MixtureCall { x, components, n, reducing, delta, tau, ideal_dx, residual_dx, out };
                check_mixture_ptrs(&call)?;
                // SAFETY: caller guarantees the validity rules above.
                unsafe { $body(call, None) }
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! mixture_departure_export {
    ($name:ident; $t:ty; $body:ident) => {
        #[doc = concat!("Mixture Helmholtz energy with the departure term through the core. Outputs change only on success.
# Safety
`x`, `components`, `ideal_dx` and `residual_dx` hold `n` entries and `pairs` holds `pairs_len`, with valid nested arrays;
non-null pointers are aligned and valid, outputs are writable and disjoint from the inputs. The detail pointer is null or
valid for one struct write.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, components: *const RmHelmholtzComponent<$t>, n: usize, reducing: *const RmHelmholtzReducing<$t>, delta: $t, tau: $t, ideal_dx: *mut $t, residual_dx: *mut $t, out: *mut RmHelmholtzMixtureValues<$t>, pairs: *const RmHelmholtzDeparturePair<$t>, pairs_len: usize, detail: *mut RmHelmholtzErrorDetail) -> i32 {
            let result = run(|| {
                let mut buffers = core::array::from_fn(|_| PairBuffers::<$t>::new());
                let mut built = [DeparturePair { f: 0.0, power: &[], gerg: &[] }; MAX_PAIRS];
                // SAFETY: caller guarantees validity of the pairs and their term arrays.
                unsafe { build_pairs(pairs, pairs_len, &mut buffers, &mut built, 9) }?;
                let call = MixtureCall { x, components, n, reducing, delta, tau, ideal_dx, residual_dx, out };
                check_mixture_ptrs(&call)?;
                // SAFETY: caller guarantees the validity rules above.
                unsafe { $body(call, Some(built.get(..pairs_len).unwrap_or(&[]))) }
            });
            // SAFETY: caller guarantees validity and exclusive use of non-null detail.
            unsafe { finish(result, detail) }
        }
    };
}
reducing_export!(rm_helmholtz_reducing_gerg; f64; RmHelmholtzGergPair; reducing_gerg; GergPair { beta_t: 0.0, gamma_t: 0.0, beta_v: 0.0, gamma_v: 0.0 });
reducing_export!(rm_helmholtz_reducing_gerg_f32; f32; RmHelmholtzGergPair; reducing_gerg; GergPair { beta_t: 0.0, gamma_t: 0.0, beta_v: 0.0, gamma_v: 0.0 });
reducing_export!(rm_helmholtz_reducing_lj; f64; RmHelmholtzLjPair; reducing_lj; LjPair { zeta_t: 0.0, zeta_v: 0.0 });
reducing_export!(rm_helmholtz_reducing_lj_f32; f32; RmHelmholtzLjPair; reducing_lj; LjPair { zeta_t: 0.0, zeta_v: 0.0 });
mixture_export!(rm_helmholtz_mixture_alpha; f64; mixture_f64);
mixture_export!(rm_helmholtz_mixture_alpha_f32; f32; mixture_f32);
departure_export!(rm_helmholtz_departure; f64);
departure_export!(rm_helmholtz_departure_f32; f32);
mixture_departure_export!(rm_helmholtz_mixture_alpha_departure; f64; mixture_f64);
mixture_departure_export!(rm_helmholtz_mixture_alpha_departure_f32; f32; mixture_f32);
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    #[cfg(not(feature = "std"))]
    use std::vec::Vec;
    fn dirty_detail() -> RmHelmholtzErrorDetail {
        RmHelmholtzErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }
    fn text_is(bytes: &[c_char], expected: &str) {
        let actual: Vec<u8> = bytes.iter().map(|b| b.to_ne_bytes()[0]).collect();
        assert_eq!(&actual[..expected.len()], expected.as_bytes());
        assert!(actual[expected.len()..].iter().all(|b| *b == 0));
        assert!(core::str::from_utf8(&actual).is_ok());
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmHelmholtzErrorDetail>(), 208);
        macro_rules! offsets { ($($f:ident: $o:expr),*) => { $(assert_eq!(offset_of!(RmHelmholtzErrorDetail, $f), $o);)* }; }
        offsets!(code:0, set:4, expected:8, found:16, index:24, expected_value:32, found_value:40, field:48, reason:80);
    }
    #[test]
    fn fault_text_and_mapping() {
        let f = fault_of(
            &Error::InvalidInput {
                name: "tau",
                reason: "r",
            },
            &["ideal", "delta", "tau", "out"],
        );
        assert_eq!(f.detail().code, 769);
        assert_eq!(f.detail().set, 0);
        text_is(&f.detail().field, "tau");
        let f = fault_of(&Error::NoConvergence { reason: "r" }, &[]);
        assert_eq!(f.detail().code, 3);
        text_is(&f.detail().field, "");
        text_is(&f.detail().reason, "r");
        assert_eq!(f.detail().set, 0);
        for (input, expected) in [
            ("1234567890123456789012345678901", 31),
            ("12345678901234567890123456789012", 31),
            ("1234567890123456789012345678901234567890", 31),
            ("123456789012345678901234567890é", 30),
        ] {
            let f = Fault {
                field: input,
                reason: input,
                ..f
            };
            text_is(&f.detail().field, &input[..expected]);
            text_is(&f.detail().reason, input);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let result = run(|| panic!("test panic"));
        let mut d = dirty_detail();
        // SAFETY: d is writable and exclusively borrowed for this call.
        assert_eq!(unsafe { finish(result, &raw mut d) }, 5);
        text_is(&d.field, "");
        text_is(&d.reason, "the library had an internal error");
    }
    fn expected_case(case: usize) -> (i32, &'static str, &'static str) {
        match case {
            0 => (513, "delta", "must be finite and greater than 0"),
            1 => (257, "d", "must be in 1..=64"),
            2 => (
                2,
                "",
                "Delta = 0 (delta = 1 and tau = 1): the second derivatives are infinite",
            ),
            3 => (1028, "out", "the pointer is null"),
            _ => (257, "power", "the array has more than 64 terms"),
        }
    }
    fn check_detail(case: usize, d: &RmHelmholtzErrorDetail) {
        let (code, field, reason) = expected_case(case);
        assert_eq!(d.code, code);
        assert_eq!(
            (d.set, d.expected, d.found),
            if case == 4 { (3, 64, 65) } else { (0, 0, 0) }
        );
        assert_eq!((d.index, d.expected_value, d.found_value), (0, 0.0, 0.0));
        text_is(&d.field, field);
        text_is(&d.reason, reason);
    }
    macro_rules! detail_call {
        ($detail:expr; $f:ident, $($arg:expr),*) => {{
            // SAFETY: inputs are live or rejected before dereference; output and detail are disjoint.
            unsafe { $f($($arg,)* $detail) }
        }};
    }
    macro_rules! detail_precision {
        ($test:ident; $case:ident; $t:ty; $ideal:ident; $res:ident; $power:ident; $non:ident) => {
            fn $case(case: usize, null_detail: bool) -> RmHelmholtzErrorDetail {
                let ideal = RmHelmholtzIdeal {
                    a1: 0.0,
                    a2: 0.0,
                    c: 1.0,
                    power: ptr::null(),
                    power_len: 0,
                    planck: ptr::null(),
                    planck_len: 0,
                };
                let power = RmHelmholtzPowerTerm {
                    n: 1.0,
                    d: 0,
                    t: 1.0,
                    l: 0,
                    gamma: 0.0,
                };
                let non = RmHelmholtzNonAnalyticTerm {
                    n: 1.0,
                    a: 3.5,
                    b: 0.9,
                    beta: 0.3,
                    big_a: 0.3,
                    big_b: 0.2,
                    big_c: 30.0,
                    big_d: 600.0,
                };
                let res = RmHelmholtzResidual {
                    power: ptr::null(),
                    power_len: 65,
                    gauss: ptr::null(),
                    gauss_len: 0,
                    nonanalytic: ptr::null(),
                    nonanalytic_len: 0,
                };
                let marker = derivs_of(Derivs::<$t> {
                    a: 7.0,
                    ..Derivs::zero()
                });
                let mut out = marker;
                let mut d = dirty_detail();
                let detail = if null_detail {
                    ptr::null_mut()
                } else {
                    &raw mut d
                };
                let got = match case {
                    0 => detail_call!(detail; $ideal, &raw const ideal, 0.0, 1.0, &raw mut out),
                    1 => detail_call!(detail; $power, &raw const power, 1, 1.0, 1.0, &raw mut out),
                    2 => detail_call!(detail; $non, &raw const non, 1, 1.0, 1.0, &raw mut out),
                    3 => detail_call!(detail; $ideal, &raw const ideal, 1.0, 1.0, ptr::null_mut()),
                    _ => detail_call!(detail; $res, &raw const res, 1.0, 1.0, &raw mut out),
                };
                assert_eq!(got, expected_case(case).0);
                assert_eq!(out, marker);
                if null_detail {
                    assert_eq!(d, dirty_detail());
                    return d;
                }
                check_detail(case, &d);
                let saved = d;
                assert_eq!(detail_call!(detail; $ideal, &raw const ideal, 1.0, 1.0, &raw mut out), 0);
                assert_eq!(d, RmHelmholtzErrorDetail {
                    code: 0, set: 0, expected: 0, found: 0, index: 0,
                    expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128]
                });
                saved
            }
            #[test]
            fn $test() {
                for case in 0..5 {
                    $case(case, false);
                    $case(case, true);
                }
            }
        };
    }
    detail_precision!(detail_double; double_case; f64; rm_helmholtz_alpha0; rm_helmholtz_alphar; rm_helmholtz_power_terms; rm_helmholtz_nonanalytic_terms);
    detail_precision!(detail_single; single_case; f32; rm_helmholtz_alpha0_f32; rm_helmholtz_alphar_f32; rm_helmholtz_power_terms_f32; rm_helmholtz_nonanalytic_terms_f32);
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        let threads: Vec<_> = (0..4)
            .map(|case| {
                std::thread::spawn(move || {
                    assert_eq!(double_case(case, false), single_case(case, false));
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }
    macro_rules! precision {
        ($d:tt; $test:ident; $t:ty; $ideal:ident; $res:ident; $power:ident; $gauss:ident; $non:ident) => {
            #[test]
            fn $test() {
                let ip = [RmHelmholtzIdealPower { n: 1.0, t: -1.0 }];
                let pe = [RmHelmholtzPlanckEinstein { v: 1.0, theta: 2.0 }];
                let p = [RmHelmholtzPowerTerm { n: 0.5, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
                let g = [RmHelmholtzGaussTerm { n: 0.1, d: 2, t: 1.0, eta: 1.0, beta: 1.0, gamma: 1.0, epsilon: 1.0 }];
                let n = [RmHelmholtzNonAnalyticTerm { n: -0.01, a: 3.5, b: 0.9, beta: 0.3, big_a: 0.3, big_b: 0.2, big_c: 30.0, big_d: 600.0 }];
                let ideal = RmHelmholtzIdeal { a1: 0.0, a2: 0.0, c: 2.5, power: ip.as_ptr(), power_len: 1, planck: pe.as_ptr(), planck_len: 1 };
                let res = RmHelmholtzResidual { power: p.as_ptr(), power_len: 1, gauss: g.as_ptr(), gauss_len: 1, nonanalytic: n.as_ptr(), nonanalytic_len: 1 };
                let ci = Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[IdealPower { n: 1.0, t: -1.0 }], planck: &[PlanckEinstein { v: 1.0, theta: 2.0 }] };
                let cr = Residual { power: &[PowerTerm { n: 0.5, d: 1, t: 1.0, l: 0, gamma: 0.0 }], gauss: &[GaussTerm { n: 0.1, d: 2, t: 1.0, eta: 1.0, beta: 1.0, gamma: 1.0, epsilon: 1.0 }], nonanalytic: &[NonAnalyticTerm { n: -0.01, a: 3.5, b: 0.9, beta: 0.3, big_a: 0.3, big_b: 0.2, big_c: 30.0, big_d: 600.0 }] };
                let marker = derivs_of(Derivs::<$t> { a: 7.0, a_d: 7.0, a_t: 7.0, a_dd: 7.0, a_dt: 7.0, a_tt: 7.0 });
                let mut out = marker;
                macro_rules! call {
                    ($d f:ident, $d ($d arg:expr),*) => {{
                        // SAFETY: inputs are live arrays or deliberately null; out is writable.
                        unsafe { $d f($d ($d arg,)* &raw mut out, ptr::null_mut()) }
                    }};
                }
                macro_rules! compare {
                    ($d code:expr, $d expected:expr) => {{
                        let expected: Result<Derivs<$t>, Error> = $d expected;
                        match expected {
                            Ok(d) => { assert_eq!($d code, 0); let e = derivs_of(d); for (a,b) in [out.a,out.a_d,out.a_t,out.a_dd,out.a_dt,out.a_tt].into_iter().zip([e.a,e.a_d,e.a_t,e.a_dd,e.a_dt,e.a_tt]) { assert_eq!(a.to_bits(), b.to_bits()); } }
                            Err(e) => { out = marker; assert_eq!($d code, error_code(&e, &[])); assert_eq!(out, marker); }
                        }
                    }};
                }
                for (delta,tau) in [(0.5,1.2),(1.0,1.0),(2.5,0.8)] {
                    compare!(call!($ideal, &raw const ideal, delta, tau), ricemath_helmholtz::alpha0(&ci,delta,tau));
                    compare!(call!($res, &raw const res, delta, tau), ricemath_helmholtz::alphar(&cr,delta,tau));
                    compare!(call!($power, p.as_ptr(), 1, delta, tau), ricemath_helmholtz::power_terms(cr.power,delta,tau));
                    compare!(call!($gauss, g.as_ptr(), 1, delta, tau), ricemath_helmholtz::gauss_terms(cr.gauss,delta,tau));
                    compare!(call!($non, n.as_ptr(), 1, delta, tau), ricemath_helmholtz::nonanalytic_terms(cr.nonanalytic,delta,tau));
                }
                let empty = RmHelmholtzResidual { power: ptr::null(), power_len: 0, gauss: ptr::null(), gauss_len: 0, nonanalytic: ptr::null(), nonanalytic_len: 0 };
                compare!(call!($res, &raw const empty, 1.0, 1.0), Ok(Derivs::zero()));
                out = marker;
                assert_eq!(call!($ideal, &raw const ideal, 0.0, 1.0), 513);
                assert_eq!(call!($ideal, &raw const ideal, 1.0, 0.0), 769);
                assert_eq!(call!($power, p.as_ptr(), 1, 1.0, 0.0), 1025);
                let bad_pe = [RmHelmholtzPlanckEinstein { theta: 0.0, ..pe[0] }];
                let bad_i = RmHelmholtzIdeal { planck: bad_pe.as_ptr(), ..ideal };
                assert_eq!(call!($ideal, &raw const bad_i, 1.0, 1.0), 257);
                for bad in [RmHelmholtzPowerTerm { d: 0, ..p[0] }, RmHelmholtzPowerTerm { t: <$t>::NAN, ..p[0] }] {
                    assert_eq!(call!($power, &raw const bad, 1, 1.0, 1.0), 257);
                }
                let long = RmHelmholtzIdeal { power_len: 65, ..ideal };
                assert_eq!(call!($ideal, &raw const long, 1.0, 1.0), 257);
                let missing = RmHelmholtzResidual { power_len: 1, ..empty };
                assert_eq!(call!($res, &raw const missing, 1.0, 1.0), 260);
                assert_eq!(call!($power, ptr::null(), 0, 1.0, 1.0), 260);
                // SAFETY: ideal is live; null output must be rejected before use.
                assert_eq!(unsafe { $ideal(&raw const ideal, 1.0, 1.0, ptr::null_mut(), ptr::null_mut()) }, 1028);
                assert_eq!(out, marker);
                let convergence = Error::NoConvergence { reason: "test" };
                let invalid = Error::InvalidInput { name: "tau", reason: "test" };
                assert_eq!(error_code(&convergence, &[]), 3);
                assert_eq!(error_code(&invalid, &["ideal", "delta", "tau", "out"]), 769);
                assert_eq!(rm_helmholtz_error_kind(1028), 4);
                for (code, name) in [(0,"ok"),(1,"invalid_input"),(2,"no_value"),(3,"no_convergence"),(4,"null_pointer"),(5,"panic"),(6,"unknown_error"),(99,"unknown")] {
                    // SAFETY: kind names are static NUL-terminated strings.
                    let text = unsafe { CStr::from_ptr(rm_helmholtz_error_kind_name(code)) };
                    assert_eq!(text.to_bytes(), name.as_bytes());
                }
                // SAFETY: version is a static NUL-terminated string.
                let version = unsafe { CStr::from_ptr(rm_helmholtz_version()) };
                assert_eq!(version.to_bytes(), ricemath_helmholtz::VERSION.as_bytes());
            }
        };
    }
    precision!($; double; f64; rm_helmholtz_alpha0; rm_helmholtz_alphar; rm_helmholtz_power_terms; rm_helmholtz_gauss_terms; rm_helmholtz_nonanalytic_terms);
    precision!($; single; f32; rm_helmholtz_alpha0_f32; rm_helmholtz_alphar_f32; rm_helmholtz_power_terms_f32; rm_helmholtz_gauss_terms_f32; rm_helmholtz_nonanalytic_terms_f32);
    macro_rules! layout {
        ($(#[$attr:meta])* $test:ident; $s:ident; $s64:expr, $s32:expr; $($field:ident: $o64:expr, $o32:expr);* ) => {
            $(#[$attr])* #[test]
            fn $test() {
                assert_eq!(size_of::<$s<f64>>(), $s64);
                assert_eq!(size_of::<$s<f32>>(), $s32);
                $(assert_eq!(offset_of!($s<f64>, $field), $o64);
                assert_eq!(offset_of!($s<f32>, $field), $o32);)*
            }
        };
    }
    layout!(ideal_power_layout; RmHelmholtzIdealPower; 16, 8; n:0,0; t:8,4);
    layout!(planck_layout; RmHelmholtzPlanckEinstein; 16, 8; v:0,0; theta:8,4);
    layout!(power_layout; RmHelmholtzPowerTerm; 40, 20; n:0,0; d:8,4; t:16,8; l:24,12; gamma:32,16);
    layout!(gauss_layout; RmHelmholtzGaussTerm; 56, 28; d:8,4; t:16,8; epsilon:48,24);
    layout!(nonanalytic_layout; RmHelmholtzNonAnalyticTerm; 64, 32; big_d:56,28);
    layout!(derivs_layout; RmHelmholtzDerivs; 48, 24; a_tt:40,20);
    layout!(#[cfg(target_pointer_width = "64")] ideal_layout; RmHelmholtzIdeal; 56, 48; power:24,16; planck:40,32);
    layout!(#[cfg(target_pointer_width = "64")] residual_layout; RmHelmholtzResidual; 48, 48; gauss:16,16; nonanalytic:32,32);

    fn case_fields(kind: &str, code: &str, field: &str) -> Vec<Vec<&'static str>> {
        let line = include_str!("../../tests/fixtures/cases.tsv")
            .lines()
            .find(|line| {
                let f: Vec<_> = line.split('\t').collect();
                f.len() == 4 && f[0] == kind && f[1] == code && f[2] == field
            })
            .unwrap();
        let value = line.split('\t').nth(3).unwrap();
        if value == "-" {
            Vec::new()
        } else {
            value.split(';').map(|v| v.split(',').collect()).collect()
        }
    }
    fn number<T: Float>(s: &str) -> T {
        T::from_f64(s.parse().unwrap())
    }
    fn integer(s: &str) -> u32 {
        s.split('.').next().unwrap().parse().unwrap()
    }
    fn fixture_inputs<T: Float>(function: &str, fluid: &str) -> Vec<Vec<T>> {
        let text = if T::MANTISSA_DIGITS == 53 {
            include_str!("../../tests/fixtures/values.tsv")
        } else {
            include_str!("../../tests/fixtures/values_f32.tsv")
        };
        text.lines()
            .filter_map(|line| {
                let f: Vec<_> = line.split('\t').collect();
                (f.len() == 15
                    && f[0] == function
                    && f[1].split('.').next() == Some(fluid)
                    && f[8] == "-")
                    .then(|| {
                        f[2..8]
                            .iter()
                            .filter(|v| **v != "-")
                            .map(|v| number(v))
                            .collect()
                    })
            })
            .collect()
    }
    macro_rules! fluid_precision {
        ($d:tt; $test:ident; $t:ty; $ap:ident, $al:ident, $av:ident, $st:ident, $den:ident, $fl:ident, $sat:ident, $sp:ident, $vb:ident, $vc:ident, $bt:ident) => {
            mod $test {
            use super::*;
            #[test]
            fn outputs_and_errors() {
                macro_rules! bits { ($d a:expr, $d b:expr) => { assert_eq!(($d a).to_bits(), ($d b).to_bits()); }; }
                macro_rules! scalar {
                    ($d f:ident, $d expected:expr; $d ($d arg:expr),*) => {{
                        let mut out: $t = -99.0;
                        assert_eq!(detail_call!(ptr::null_mut(); $d f, $d ($d arg,)* &raw mut out), 0);
                        bits!(out, $d expected.unwrap());
                    }};
                }
                macro_rules! state_bits { ($d a:expr, $d b:expr) => {{
                    let a = $d a; let b = $d b;
                    for (a,b) in [a.p,a.z,a.u,a.h,a.s,a.a,a.g,a.cv,a.cp,a.w,a.dp_drho,a.dp_dt,a.ln_phi].into_iter().zip(b.to_array()) { bits!(a,b); }
                }}; }
                for code in ["1", "2"] {
                    let ideal_code = code;
                    let c = case_fields("ideal", ideal_code, "const");
                    let ip: Vec<_> = case_fields("ideal", ideal_code, "power").iter().map(|v| RmHelmholtzIdealPower { n: number::<$t>(v[0]), t: number(v[1]) }).collect();
                    let pe: Vec<_> = case_fields("ideal", ideal_code, "planck").iter().map(|v| RmHelmholtzPlanckEinstein { v: number::<$t>(v[0]), theta: number(v[1]) }).collect();
                    let power: Vec<_> = case_fields("power", "2", "terms").iter().map(|v| RmHelmholtzPowerTerm { n: number::<$t>(v[0]), d: integer(v[1]), t: number(v[2]), l: integer(v[3]), gamma: number(v[4]) }).collect();
                    let gauss: Vec<_> = case_fields("gauss", "1", "terms").iter().map(|v| RmHelmholtzGaussTerm { n: number::<$t>(v[0]), d: integer(v[1]), t: number(v[2]), eta: number(v[3]), beta: number(v[4]), gamma: number(v[5]), epsilon: number(v[6]) }).collect();
                    let non: Vec<_> = case_fields("nonanalytic", "1", "terms").iter().map(|v| RmHelmholtzNonAnalyticTerm { n: number::<$t>(v[0]), a: number(v[1]), b: number(v[2]), beta: number(v[3]), big_a: number(v[4]), big_b: number(v[5]), big_c: number(v[6]), big_d: number(v[7]) }).collect();
                    let ideal = RmHelmholtzIdeal { a1: number(c[0][0]), a2: number(c[0][1]), c: number(c[0][2]), power: ip.as_ptr(), power_len: ip.len(), planck: pe.as_ptr(), planck_len: pe.len() };
                    let residual = RmHelmholtzResidual { power: power.as_ptr(), power_len: power.len(), gauss: gauss.as_ptr(), gauss_len: if code == "1" {0} else {gauss.len()}, nonanalytic: non.as_ptr(), nonanalytic_len: usize::from(code == "2") };
                    let value = |field| number::<$t>(case_fields("fluid", code, field)[0][0]);
                    let fluid = RmHelmholtzFluid { t_red: value("t_red"), rho_red: value("rho_red"), r: value("r"), molar_mass: value("molar_mass"), t_crit: value("t_crit"), p_crit: value("p_crit"), rho_crit: value("rho_crit"), rho_max: value("rho_max"), ideal, residual };
                    let ci: Vec<_> = ip.iter().copied().map(Into::into).collect();
                    let cp: Vec<_> = pe.iter().copied().map(Into::into).collect();
                    let cr: Vec<_> = power.iter().copied().map(Into::into).collect();
                    let cg: Vec<_> = gauss.iter().copied().map(Into::into).collect();
                    let cn: Vec<_> = non.iter().copied().map(Into::into).collect();
                    let core = Fluid { t_red: value("t_red"), rho_red: value("rho_red"), r: value("r"), molar_mass: value("molar_mass"), t_crit: value("t_crit"), p_crit: value("p_crit"), rho_crit: value("rho_crit"), rho_max: value("rho_max"), ideal: Ideal { a1: ideal.a1, a2: ideal.a2, c: ideal.c, power: &ci, planck: &cp }, residual: Residual { power: &cr, gauss: &cg[..residual.gauss_len], nonanalytic: &cn[..residual.nonanalytic_len] } };
                    let a: Vec<_> = case_fields("ancillary", "1", "terms").iter().map(|v| RmHelmholtzAncillaryTerm { n: number::<$t>(v[0]), t: number(v[1]) }).collect();
                    let ca: Vec<_> = a.iter().copied().map(Into::into).collect();
                    for t in [0.7 * fluid.t_crit, fluid.t_crit] {
                        scalar!($ap, ricemath_helmholtz::ancillary_pressure(&ca,core.t_crit,core.p_crit,t); a.as_ptr(),a.len(),fluid.t_crit,fluid.p_crit,t);
                        scalar!($al, ricemath_helmholtz::ancillary_liquid_density(&ca,core.t_crit,core.rho_crit,t); a.as_ptr(),a.len(),fluid.t_crit,fluid.rho_crit,t);
                        scalar!($av, ricemath_helmholtz::ancillary_vapor_density(&ca,core.t_crit,core.rho_crit,t); a.as_ptr(),a.len(),fluid.t_crit,fluid.rho_crit,t);
                    }
                    let states = fixture_inputs::<$t>("state",code);
                    for v in states.iter().filter(|v| v[2] == 0.0).take(2) {
                        let expected = ricemath_helmholtz::state(&core,v[0],v[1]).unwrap();
                        let mut out = state_of(State { p: -99.0, z: -99.0, u: -99.0, h: -99.0, s: -99.0, a: -99.0, g: -99.0, cv: -99.0, cp: -99.0, w: -99.0, dp_drho: -99.0, dp_dt: -99.0, ln_phi: -99.0 });
                        assert_eq!(detail_call!(ptr::null_mut(); $st, &raw const fluid,v[0],v[1],&raw mut out),0);
                        state_bits!(out,expected);
                    }
                    let v = &fixture_inputs::<$t>("density_pt",code)[0];
                    for (phase,kind) in [(0,Phase::Liquid),(1,Phase::Vapor),(2,Phase::Stable)] {
                        scalar!($den, ricemath_helmholtz::density_pt(&core,v[0],v[1],kind); &raw const fluid,v[0],v[1],phase);
                    }
                    let v = &fixture_inputs::<$t>("flash_pt",code)[0];
                    let expected = ricemath_helmholtz::flash_pt(&core,v[0],v[1]).unwrap();
                    let mut out = RmHelmholtzFlash { phase: -1, rho: -1.0, state: state_of(State { p: -99.0, z: -99.0, u: -99.0, h: -99.0, s: -99.0, a: -99.0, g: -99.0, cv: -99.0, cp: -99.0, w: -99.0, dp_drho: -99.0, dp_dt: -99.0, ln_phi: -99.0 }) };
                    assert_eq!(detail_call!(ptr::null_mut(); $fl,&raw const fluid,v[0],v[1],&raw mut out),0);
                    assert_eq!(out.phase, match expected.phase { FlashPhase::Liquid => 0, FlashPhase::Vapor => 1, FlashPhase::Supercritical => 2, _ => -1 });
                    bits!(out.rho,expected.rho); state_bits!(out.state,expected.state);
                    let v = &fixture_inputs::<$t>("saturation_t",code)[0];
                    let e = ricemath_helmholtz::saturation_t(&core,v[0],v[1],v[2]).unwrap();
                    let mut out = RmHelmholtzSaturation { p: -1.0, rho_l: -1.0, rho_v: -1.0, iterations: 0 };
                    assert_eq!(detail_call!(ptr::null_mut(); $sat,&raw const fluid,v[0],v[1],v[2],&raw mut out),0);
                    bits!(out.p,e.p); bits!(out.rho_l,e.rho_l); bits!(out.rho_v,e.rho_v); assert_eq!(out.iterations,e.iterations);
                    let v = &fixture_inputs::<$t>("saturation_p",code)[0];
                    let e = ricemath_helmholtz::saturation_p(&core,v[0],v[1],v[2],v[3]).unwrap();
                    let mut out = RmHelmholtzSaturationP { t: -1.0, rho_l: -1.0, rho_v: -1.0, iterations: 0 };
                    assert_eq!(detail_call!(ptr::null_mut(); $sp,&raw const fluid,v[0],v[1],v[2],v[3],&raw mut out),0);
                    bits!(out.t,e.t); bits!(out.rho_l,e.rho_l); bits!(out.rho_v,e.rho_v); assert_eq!(out.iterations,e.iterations);
                    let v = &fixture_inputs::<$t>("virial_b",code)[0]; scalar!($vb,ricemath_helmholtz::virial_b(&core,v[0]); &raw const fluid,v[0]);
                    let v = &fixture_inputs::<$t>("virial_c",code)[0]; scalar!($vc,ricemath_helmholtz::virial_c(&core,v[0]); &raw const fluid,v[0]);
                    let v = &fixture_inputs::<$t>("boyle_temperature",code)[0]; scalar!($bt,ricemath_helmholtz::boyle_temperature(&core,v[0],v[1]); &raw const fluid,v[0],v[1]);
                    let marker = state_of(ricemath_helmholtz::state(&core,core.t_crit*2.0,1.0).unwrap());
                    check_errors(fluid, &power, &a, marker);
                }
            }
            fn check_errors(fluid: RmHelmholtzFluid<$t>, power: &[RmHelmholtzPowerTerm<$t>], a: &[RmHelmholtzAncillaryTerm<$t>], marker: RmHelmholtzState<$t>) {
                let residual = fluid.residual;
                    for null_detail in [false,true] {
                        let mut d = dirty_detail(); let dp = if null_detail {ptr::null_mut()} else {&raw mut d};
                        let mut out = marker;
                        assert_eq!(detail_call!(dp; $st,&raw const fluid,300.0,-1.0,&raw mut out),769);
                        assert_eq!(out,marker);
                        if !null_detail { text_is(&d.field,"rho"); text_is(&d.reason,"must be finite and greater than 0"); }
                        assert_eq!(detail_call!(dp; $st,ptr::null(),300.0,1.0,&raw mut out),260);
                        if !null_detail { text_is(&d.field,"fluid"); text_is(&d.reason,"the pointer is null"); }
                        let bad = RmHelmholtzFluid { t_red: 0.0, ..fluid };
                        assert_eq!(detail_call!(dp; $st,&raw const bad,300.0,1.0,&raw mut out),257);
                        let bad_term = RmHelmholtzPowerTerm { t: <$t>::NAN, ..power[0] };
                        let bad = RmHelmholtzFluid { residual: RmHelmholtzResidual { power: &raw const bad_term, power_len: 1, ..residual }, ..fluid };
                        assert_eq!(detail_call!(dp; $st,&raw const bad,300.0,1.0,&raw mut out),257);
                        let bad = RmHelmholtzFluid { residual: RmHelmholtzResidual { gauss_len: 65, ..residual }, ..fluid };
                        assert_eq!(detail_call!(dp; $st,&raw const bad,300.0,1.0,&raw mut out),257);
                        assert_eq!(out,marker);
                        let mut scalar: $t = -99.0;
                        assert_eq!(detail_call!(dp; $den,&raw const fluid,1.0,300.0,3,&raw mut scalar),1025);
                        if !null_detail { text_is(&d.field,"phase"); text_is(&d.reason,"the code is not 0, 1 or 2"); }
                        for (terms,tc,t,want) in [(a.as_ptr(),fluid.t_crit,2.0*fluid.t_crit,1281),(a.as_ptr(),0.0,1.0,769)] {
                            assert_eq!(detail_call!(dp; $ap,terms,a.len(),tc,fluid.p_crit,t,&raw mut scalar),want);
                        }
                        let bad = RmHelmholtzAncillaryTerm { n: 1.0, t: 0.0 };
                        assert_eq!(detail_call!(dp; $ap,&raw const bad,1,fluid.t_crit,fluid.p_crit,300.0,&raw mut scalar),257);
                        assert_eq!(scalar.to_bits(),<$t>::from_f64(-99.0).to_bits());
                        let marker = RmHelmholtzSaturation { p: -1.0, rho_l: -1.0, rho_v: -1.0, iterations: 0 }; let mut out = marker;
                        assert_eq!(detail_call!(dp; $sat,&raw const fluid,300.0,10.0,10.0,&raw mut out),1025);
                        assert_eq!(out,marker);
                        if !null_detail { text_is(&d.field,"rho_v0"); text_is(&d.reason,"must be less than rho_l0"); }
                        assert_eq!(detail_call!(dp; $sp,&raw const fluid,1.0,300.0,10.0,1.0,ptr::null_mut()),1540);
                    }
            }
            }
        };
    }
    fluid_precision!($; fluid_double; f64; rm_helmholtz_ancillary_pressure,rm_helmholtz_ancillary_liquid_density,rm_helmholtz_ancillary_vapor_density,rm_helmholtz_state,rm_helmholtz_density_pt,rm_helmholtz_flash_pt,rm_helmholtz_saturation_t,rm_helmholtz_saturation_p,rm_helmholtz_virial_b,rm_helmholtz_virial_c,rm_helmholtz_boyle_temperature);
    fluid_precision!($; fluid_single; f32; rm_helmholtz_ancillary_pressure_f32,rm_helmholtz_ancillary_liquid_density_f32,rm_helmholtz_ancillary_vapor_density_f32,rm_helmholtz_state_f32,rm_helmholtz_density_pt_f32,rm_helmholtz_flash_pt_f32,rm_helmholtz_saturation_t_f32,rm_helmholtz_saturation_p_f32,rm_helmholtz_virial_b_f32,rm_helmholtz_virial_c_f32,rm_helmholtz_boyle_temperature_f32);
    layout!(ancillary_layout; RmHelmholtzAncillaryTerm; 16,8; t:8,4);
    layout!(state_layout; RmHelmholtzState; 104,52; ln_phi:96,48);
    layout!(saturation_layout; RmHelmholtzSaturation; 32,16; iterations:24,12);
    layout!(saturation_p_layout; RmHelmholtzSaturationP; 32,16; iterations:24,12);
    layout!(flash_layout; RmHelmholtzFlash; 120,60; rho:8,4; state:16,8);
    layout!(#[cfg(target_pointer_width = "64")] fluid_layout; RmHelmholtzFluid; 168,128; ideal:64,32; residual:120,80);
}
#[cfg(test)]
mod mutant_tests {
    use super::*;
    fn state_of_ones() -> State<f64> {
        State {
            p: 1.0,
            z: 2.0,
            u: 3.0,
            h: 4.0,
            s: 5.0,
            a: 6.0,
            g: 7.0,
            cv: 8.0,
            cp: 9.0,
            w: 10.0,
            dp_drho: 11.0,
            dp_dt: 12.0,
            ln_phi: 13.0,
        }
    }
    #[test]
    fn at_keeps_kind_when_index_overflows() {
        let f = Fault::new(260, "x", "y").at(i32::MAX as usize);
        assert_eq!(f.code, 4);
        let f = Fault::new(4, "x", "y").at(2);
        assert_eq!(f.code, 4 + 256 * 3);
    }
    #[test]
    fn density_flash_single_arm() {
        let v = density_flash_of(DensityFlash::Single(state_of_ones())).unwrap();
        assert_eq!(
            (v.phase, v.quality, v.state.p, v.state.ln_phi),
            (0, 0.0, 1.0, 13.0)
        );
        assert_eq!((v.flash.t, v.flash.rho), (0.0, 0.0));
    }
    #[test]
    fn density_flash_two_phase_arm() {
        let flash = QualityFlash {
            t: 1.0,
            p: 2.0,
            rho_l: 3.0,
            rho_v: 4.0,
            rho: 5.0,
            u: 6.0,
            h: 7.0,
            s: 8.0,
        };
        let v = density_flash_of(DensityFlash::TwoPhase {
            quality: 0.25,
            flash,
        })
        .unwrap();
        assert_eq!(
            (v.phase, v.quality, v.state.p, v.flash.t, v.flash.s),
            (1, 0.25, 0.0, 1.0, 8.0)
        );
    }
    #[test]
    fn check_fields_reports_invalid_input_only() {
        let bad: Result<f64, Error> = Err(Error::InvalidInput {
            name: "terms",
            reason: "r",
        });
        let f = check_fields(&bad, 3).unwrap_err();
        assert_eq!(f.code, 1 + 256 * 4);
        assert_eq!(f.field, "terms");
        let none: Result<f64, Error> = Err(Error::NoValue { reason: "r" });
        assert!(check_fields(&none, 0).is_ok());
        assert!(check_fields(&Ok::<f64, Error>(1.0), 0).is_ok());
    }
    #[test]
    fn is_null_per_type() {
        let x = 1.0_f64;
        let p: *const f64 = &raw const x;
        assert!(!IsNull::null(p));
        assert!(IsNull::null(core::ptr::null::<f64>()));
        assert!(!IsNull::null(0.0_f64));
        assert!(!IsNull::null(1.5_f64));
        assert!(!IsNull::null(0.0_f32));
        assert!(!IsNull::null(0_usize));
        assert!(!IsNull::null(7_usize));
    }
    #[test]
    fn copy_text_cuts_at_char_boundary_and_keeps_nul() {
        let mut out = [0; 2];
        copy_text("é", &mut out);
        assert_eq!(out, [0, 0]);
        let mut out = [0; 4];
        copy_text("abcdef", &mut out);
        assert_eq!(out.map(|c| c.to_ne_bytes()[0]), [b'a', b'b', b'c', 0]);
    }
}
