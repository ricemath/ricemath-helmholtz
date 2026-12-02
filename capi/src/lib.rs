//! Thin, stateless C layer: no formulas, allocation, or error record.
//! Codes are kind + 256 * (input position + 1), or kind without a named input.
//! Output is written once on success and remains unchanged on errors.
//! Each coefficient array holds at most 64 terms, copied to stack buffers.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_helmholtz::{
    Derivs, Error, Float, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, PlanckEinstein, PowerTerm,
    Residual,
};

// Core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it holds the panic handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_HELMHOLTZ_OK: i32 = 0;
/// `Error::InvalidInput`.
pub const RM_HELMHOLTZ_INVALID_INPUT: i32 = 1;
/// `Error::NoValue`.
pub const RM_HELMHOLTZ_NO_VALUE: i32 = 2;
/// `Error::NoConvergence`.
pub const RM_HELMHOLTZ_NO_CONVERGENCE: i32 = 3;
/// A required pointer is null.
pub const RM_HELMHOLTZ_NULL_POINTER: i32 = 4;
/// A core call panicked.
pub const RM_HELMHOLTZ_PANIC: i32 = 5;
/// An error variant unknown to this version.
pub const RM_HELMHOLTZ_UNKNOWN_ERROR: i32 = 6;
/// Maximum number of terms in any one caller array.
pub const RM_HELMHOLTZ_MAX_TERMS: usize = 64;

macro_rules! c_struct {
    ($name:ident { $($f:ident: $ty:ty),* }) => {
        #[doc = concat!("C layout of `", stringify!($name), "`.")]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = concat!("The `", stringify!($f), "` field, in core order.")] pub $f: $ty,)* }
    };
}
macro_rules! term {
    ($name:ident, $core:ident { $($f:ident: $ty:ty),* }) => {
        c_struct!($name { $($f: $ty),* });
        impl<T: Float> From<$name<T>> for $core<T> {
            fn from(v: $name<T>) -> Self { Self { $($f: v.$f,)* } }
        }
    };
}
term!(RmHelmholtzIdealPower, IdealPower { n: T, t: T });
term!(RmHelmholtzPlanckEinstein, PlanckEinstein { v: T, theta: T });
term!(
    RmHelmholtzPowerTerm,
    PowerTerm {
        n: T,
        d: u32,
        t: T,
        l: u32,
        gamma: T
    }
);
term!(
    RmHelmholtzGaussTerm,
    GaussTerm {
        n: T,
        d: u32,
        t: T,
        eta: T,
        beta: T,
        gamma: T,
        epsilon: T
    }
);
term!(
    RmHelmholtzNonAnalyticTerm,
    NonAnalyticTerm {
        n: T,
        a: T,
        b: T,
        beta: T,
        big_a: T,
        big_b: T,
        big_c: T,
        big_d: T
    }
);
c_struct!(RmHelmholtzIdeal { a1: T, a2: T, c: T, power: *const RmHelmholtzIdealPower<T>, power_len: usize, planck: *const RmHelmholtzPlanckEinstein<T>, planck_len: usize });
c_struct!(RmHelmholtzResidual { power: *const RmHelmholtzPowerTerm<T>, power_len: usize, gauss: *const RmHelmholtzGaussTerm<T>, gauss_len: usize, nonanalytic: *const RmHelmholtzNonAnalyticTerm<T>, nonanalytic_len: usize });
c_struct!(RmHelmholtzDerivs {
    a: T,
    a_d: T,
    a_t: T,
    a_dd: T,
    a_dt: T,
    a_tt: T
});

/// Fixed stack storage for all five core term types.
#[derive(Debug)]
pub struct RmHelmholtzTerms<T> {
    ideal: [IdealPower<T>; RM_HELMHOLTZ_MAX_TERMS],
    planck: [PlanckEinstein<T>; RM_HELMHOLTZ_MAX_TERMS],
    power: [PowerTerm<T>; RM_HELMHOLTZ_MAX_TERMS],
    gauss: [GaussTerm<T>; RM_HELMHOLTZ_MAX_TERMS],
    nonanalytic: [NonAnalyticTerm<T>; RM_HELMHOLTZ_MAX_TERMS],
}
impl<T: Float> Default for RmHelmholtzTerms<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: Float> RmHelmholtzTerms<T> {
    /// Creates valid zero terms in every buffer entry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ideal: [IdealPower {
                n: T::ZERO,
                t: T::ZERO,
            }; RM_HELMHOLTZ_MAX_TERMS],
            planck: [PlanckEinstein {
                v: T::ZERO,
                theta: T::ONE,
            }; RM_HELMHOLTZ_MAX_TERMS],
            power: [PowerTerm {
                n: T::ZERO,
                d: 1,
                t: T::ZERO,
                l: 0,
                gamma: T::ZERO,
            }; RM_HELMHOLTZ_MAX_TERMS],
            gauss: [GaussTerm {
                n: T::ZERO,
                d: 1,
                t: T::ZERO,
                eta: T::ZERO,
                beta: T::ZERO,
                gamma: T::ZERO,
                epsilon: T::ZERO,
            }; RM_HELMHOLTZ_MAX_TERMS],
            nonanalytic: [NonAnalyticTerm {
                n: T::ZERO,
                a: T::ONE,
                b: T::ONE,
                beta: T::from_f64(0.5),
                big_a: T::ONE,
                big_b: T::ONE,
                big_c: T::ONE,
                big_d: T::ONE,
            }; RM_HELMHOLTZ_MAX_TERMS],
        }
    }
}
unsafe fn copy_terms<C: Copy, R: From<C>>(
    p: *const C,
    len: usize,
    buf: &mut [R],
) -> Result<&[R], i32> {
    if len > RM_HELMHOLTZ_MAX_TERMS {
        return Err(RM_HELMHOLTZ_INVALID_INPUT);
    }
    if len == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(RM_HELMHOLTZ_NULL_POINTER);
    }
    // SAFETY: caller guarantees a readable, aligned array of len entries.
    let src = unsafe { core::slice::from_raw_parts(p, len) };
    for (dst, value) in buf.iter_mut().zip(src) {
        *dst = R::from(*value);
    }
    Ok(buf.get(..len).ok_or(RM_HELMHOLTZ_INVALID_INPUT)?)
}
/// Copies ideal arrays into the fixed buffer.
/// # Errors
/// Returns an error kind for excessive length or a required null array.
/// # Safety
/// Nonempty arrays of at most 64 entries must be aligned, initialized, and readable.
pub unsafe fn build_ideal<'a, T: Float>(
    p: &RmHelmholtzIdeal<T>,
    buf: &'a mut RmHelmholtzTerms<T>,
) -> Result<Ideal<'a, T>, i32> {
    // SAFETY: caller guarantees validity of the power array.
    let power = unsafe { copy_terms(p.power, p.power_len, &mut buf.ideal) }?;
    // SAFETY: caller guarantees validity of the Planck-Einstein array.
    let planck = unsafe { copy_terms(p.planck, p.planck_len, &mut buf.planck) }?;
    Ok(Ideal {
        a1: p.a1,
        a2: p.a2,
        c: p.c,
        power,
        planck,
    })
}
/// Copies residual arrays into the fixed buffer.
/// # Errors
/// Returns an error kind for excessive length or a required null array.
/// # Safety
/// Nonempty arrays of at most 64 entries must be aligned, initialized, and readable.
pub unsafe fn build_residual<'a, T: Float>(
    p: &RmHelmholtzResidual<T>,
    buf: &'a mut RmHelmholtzTerms<T>,
) -> Result<Residual<'a, T>, i32> {
    // SAFETY: caller guarantees validity of the power array.
    let power = unsafe { copy_terms(p.power, p.power_len, &mut buf.power) }?;
    // SAFETY: caller guarantees validity of the Gaussian array.
    let gauss = unsafe { copy_terms(p.gauss, p.gauss_len, &mut buf.gauss) }?;
    // SAFETY: caller guarantees validity of the nonanalytic array.
    let nonanalytic =
        unsafe { copy_terms(p.nonanalytic, p.nonanalytic_len, &mut buf.nonanalytic) }?;
    Ok(Residual {
        power,
        gauss,
        nonanalytic,
    })
}
/// Converts core derivatives without changing any bits.
#[must_use]
pub fn derivs_of<T: Float>(d: Derivs<T>) -> RmHelmholtzDerivs<T> {
    RmHelmholtzDerivs {
        a: d.a,
        a_d: d.a_d,
        a_t: d.a_t,
        a_dd: d.a_dd,
        a_dt: d.a_dt,
        a_tt: d.a_tt,
    }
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
fn run<T: Float>(f: impl FnOnce() -> Result<Derivs<T>, i32>) -> Result<Derivs<T>, i32> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f))
            .unwrap_or(Err(RM_HELMHOLTZ_PANIC))
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}
macro_rules! export {
    ($name:ident, $t:ty, $input:ident, $build:ident, $core:ident) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core. Output changes only on success.
# Safety
Non-null pointers must be aligned and valid for their declared arrays; out must be writable and must not overlap inputs.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(p: *const $input<$t>, delta: $t, tau: $t, out: *mut RmHelmholtzDerivs<$t>) -> i32 {
            if p.is_null() { return RM_HELMHOLTZ_NULL_POINTER + 256; }
            if out.is_null() { return RM_HELMHOLTZ_NULL_POINTER + 1024; }
            // SAFETY: caller guarantees the top-level struct is readable and aligned.
            let p = unsafe { &*p };
            let result = run(|| {
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of the nested arrays.
                let model = unsafe { $build(p, &mut buf) }.map_err(|kind| kind + 256)?;
                model.check().map_err(|e| error_code(&e, &[]) + 256)?;
                ricemath_helmholtz::$core(&model, delta, tau).map_err(|e| error_code(&e, &["model", "delta", "tau", "out"]))
            });
            finish!(result, out)
        }
    };
}
macro_rules! finish {
    ($result:expr, $out:ident) => {
        match $result {
            Ok(d) => {
                // SAFETY: caller guarantees out is aligned and writable; inputs are no longer used.
                unsafe {
                    $out.write(derivs_of(d));
                }
                RM_HELMHOLTZ_OK
            }
            Err(code) => code,
        }
    };
}
macro_rules! export_terms {
    ($name:ident, $t:ty, $input:ident, $field:ident, $core:ident) => {
        #[doc = concat!("Evaluates `", stringify!($core), "` through the core. Output changes only on success.
# Safety
Non-null pointers must be aligned and valid for terms_len entries; out must be writable and must not overlap terms.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(terms: *const $input<$t>, terms_len: usize, delta: $t, tau: $t, out: *mut RmHelmholtzDerivs<$t>) -> i32 {
            if terms.is_null() { return RM_HELMHOLTZ_NULL_POINTER + 256; }
            if out.is_null() { return RM_HELMHOLTZ_NULL_POINTER + 1280; }
            let result = run(|| {
                let mut buf = RmHelmholtzTerms::new();
                // SAFETY: caller guarantees validity of the term array.
                let terms = unsafe { copy_terms(terms, terms_len, &mut buf.$field) }.map_err(|kind| kind + 256)?;
                let mut model = Residual { power: &[], gauss: &[], nonanalytic: &[] };
                model.$field = terms;
                model.check().map_err(|e| error_code(&e, &[]) + 256)?;
                ricemath_helmholtz::$core(terms, delta, tau).map_err(|e| error_code(&e, &["terms", "terms_len", "delta", "tau", "out"]))
            });
            finish!(result, out)
        }
    };
}
export!(
    rm_helmholtz_alpha0,
    f64,
    RmHelmholtzIdeal,
    build_ideal,
    alpha0
);
export!(
    rm_helmholtz_alpha0_f32,
    f32,
    RmHelmholtzIdeal,
    build_ideal,
    alpha0
);
export!(
    rm_helmholtz_alphar,
    f64,
    RmHelmholtzResidual,
    build_residual,
    alphar
);
export!(
    rm_helmholtz_alphar_f32,
    f32,
    RmHelmholtzResidual,
    build_residual,
    alphar
);
export_terms!(
    rm_helmholtz_power_terms,
    f64,
    RmHelmholtzPowerTerm,
    power,
    power_terms
);
export_terms!(
    rm_helmholtz_power_terms_f32,
    f32,
    RmHelmholtzPowerTerm,
    power,
    power_terms
);
export_terms!(
    rm_helmholtz_gauss_terms,
    f64,
    RmHelmholtzGaussTerm,
    gauss,
    gauss_terms
);
export_terms!(
    rm_helmholtz_gauss_terms_f32,
    f32,
    RmHelmholtzGaussTerm,
    gauss,
    gauss_terms
);
export_terms!(
    rm_helmholtz_nonanalytic_terms,
    f64,
    RmHelmholtzNonAnalyticTerm,
    nonanalytic,
    nonanalytic_terms
);
export_terms!(
    rm_helmholtz_nonanalytic_terms_f32,
    f32,
    RmHelmholtzNonAnalyticTerm,
    nonanalytic,
    nonanalytic_terms
);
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
        let mut i = 0;
        while i < ricemath_helmholtz::VERSION.len() {
            bytes[i] = ricemath_helmholtz::VERSION.as_bytes()[i];
            i += 1;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    macro_rules! precision {
        ($test:ident, $t:ty, $ideal:ident, $res:ident, $power:ident, $gauss:ident, $non:ident) => {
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
                    ($f:ident, $($arg:expr),*) => {{
                        // SAFETY: inputs are live arrays or deliberately null; out is writable.
                        unsafe { $f($($arg,)* &raw mut out) }
                    }};
                }
                macro_rules! compare {
                    ($code:expr, $expected:expr) => {{
                        let expected: Result<Derivs<$t>, Error> = $expected;
                        match expected {
                            Ok(d) => { assert_eq!($code, 0); let e = derivs_of(d); for (a,b) in [out.a,out.a_d,out.a_t,out.a_dd,out.a_dt,out.a_tt].into_iter().zip([e.a,e.a_d,e.a_t,e.a_dd,e.a_dt,e.a_tt]) { assert_eq!(a.to_bits(), b.to_bits()); } }
                            Err(e) => { out = marker; assert_eq!($code, error_code(&e, &[])); assert_eq!(out, marker); }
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
                assert_eq!(unsafe { $ideal(&raw const ideal, 1.0, 1.0, ptr::null_mut()) }, 1028);
                assert_eq!(out, marker);
            }
        };
    }
    precision!(
        double,
        f64,
        rm_helmholtz_alpha0,
        rm_helmholtz_alphar,
        rm_helmholtz_power_terms,
        rm_helmholtz_gauss_terms,
        rm_helmholtz_nonanalytic_terms
    );
    precision!(
        single,
        f32,
        rm_helmholtz_alpha0_f32,
        rm_helmholtz_alphar_f32,
        rm_helmholtz_power_terms_f32,
        rm_helmholtz_gauss_terms_f32,
        rm_helmholtz_nonanalytic_terms_f32
    );
    #[test]
    fn codes_and_version() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "tau",
                    reason: "test"
                },
                &["ideal", "delta", "tau", "out"]
            ),
            769
        );
        assert_eq!(rm_helmholtz_error_kind(1028), 4);
        for (code, name) in [
            (0, "ok"),
            (1, "invalid_input"),
            (2, "no_value"),
            (3, "no_convergence"),
            (4, "null_pointer"),
            (5, "panic"),
            (6, "unknown_error"),
            (99, "unknown"),
        ] {
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_helmholtz_error_kind_name(code)) }.to_bytes(),
                name.as_bytes()
            );
        }
        // SAFETY: version is a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_helmholtz_version()) }.to_bytes(),
            ricemath_helmholtz::VERSION.as_bytes()
        );
    }
    #[test]
    fn layouts() {
        macro_rules! layout {
            ($s:ident, $t:ty, $size:expr, $($field:ident: $off:expr),* $(,)?) => { assert_eq!(size_of::<$s<$t>>(), $size); $(assert_eq!(offset_of!($s<$t>, $field), $off);)* };
        }
        layout!(RmHelmholtzIdealPower, f64, 16, n:0,t:8);
        layout!(RmHelmholtzIdealPower, f32, 8, n:0,t:4);
        layout!(RmHelmholtzPlanckEinstein, f64, 16, v:0,theta:8);
        layout!(RmHelmholtzPlanckEinstein, f32, 8, v:0,theta:4);
        layout!(RmHelmholtzPowerTerm, f64, 40, n:0,d:8,t:16,l:24,gamma:32);
        layout!(RmHelmholtzPowerTerm, f32, 20, n:0,d:4,t:8,l:12,gamma:16);
        layout!(RmHelmholtzGaussTerm, f64, 56, d:8,t:16,epsilon:48);
        layout!(RmHelmholtzGaussTerm, f32, 28, epsilon:24);
        layout!(RmHelmholtzNonAnalyticTerm, f64, 64, big_d:56);
        layout!(RmHelmholtzNonAnalyticTerm, f32, 32, big_d:28);
        layout!(RmHelmholtzDerivs, f64, 48, a_tt:40);
        layout!(RmHelmholtzDerivs, f32, 24, a_tt:20);
        #[cfg(target_pointer_width = "64")]
        {
            layout!(RmHelmholtzIdeal, f64, 56, power:24,planck:40);
            layout!(RmHelmholtzIdeal, f32, 48, power:16,planck:32);
            layout!(RmHelmholtzResidual, f64, 48, gauss:16,nonanalytic:32);
            layout!(RmHelmholtzResidual, f32, 48, gauss:16,nonanalytic:32);
        }
    }
}
