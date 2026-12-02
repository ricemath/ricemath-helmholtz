//! Thin, stateless C layer: no formulas, allocation, or error record. Codes are
//! kind + 256 * (input position + 1), or kind without a named input.
//! Output changes once on success; at most 64 terms per array, copied to stack buffers.
#![cfg_attr(not(feature = "std"), no_std)]
// Hosted static and dynamic libraries use the host panic runtime even without std math.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use core::ffi::c_char;
use ricemath_helmholtz::{
    Derivs, Error, Float, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, PlanckEinstein, PowerTerm,
    Residual,
};
// Core functions return errors and do not panic; the final Rust firmware artifact holds the panic handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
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
        /// Fixed stack storage for all five core term types.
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
buffers!(ideal: IdealPower { n: T::ZERO, t: T::ZERO };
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
    ($fn:ident; $input:ident; $core:ident; $($field:ident: $len:ident => $buf:ident),*; $($scalar:ident),*) => {
        /// Copies caller arrays into the fixed buffer.
        /// # Errors
        /// Returns a fault for excessive length or a required null array.
        /// # Safety
        /// Nonempty arrays of at most 64 entries must be aligned, initialized, and readable.
        pub unsafe fn $fn<'a, T: Float>(p: &$input<T>, buf: &'a mut RmHelmholtzTerms<T>) -> Result<$core<'a, T>, Fault> {
            $(// SAFETY: caller guarantees validity of this nested coefficient array.
            let $field = unsafe { copy_terms(p.$field, p.$len, &mut buf.$buf, stringify!($field)) }?;)*
            Ok($core { $($scalar: p.$scalar,)* $($field,)* })
        }
    };
}
builder!(build_ideal; RmHelmholtzIdeal; Ideal; power: power_len => ideal, planck: planck_len => planck; a1, a2, c);
builder!(build_residual; RmHelmholtzResidual; Residual; power: power_len => power, gauss: gauss_len => gauss, nonanalytic: nonanalytic_len => nonanalytic; );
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
}
