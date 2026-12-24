//! Optional uncertainty layer of the C API: the `_propagate` exports.
//!
//! The plain exports of the parent module do not change. Each export here takes the plain
//! arguments that stay exact, then the measured inputs as arrays: `value`, `std_dev` and an
//! optional row-major `correlation` table. It writes one `RmMeasuredOut` (value, standard
//! deviation, note) and, when `out_grad` is not null, the full gradient. Output memory changes
//! only when the call returns 0. Single-precision calls widen to `f64` and round once at the
//! end, as the Rust `_u_f32` forms do; the value is the plain `f32` result.
use super::{
    Fault, RM_HELMHOLTZ_NULL_POINTER, RM_HELMHOLTZ_UNKNOWN_ERROR, RmHelmholtzAncillaryTerm,
    RmHelmholtzErrorDetail, copy_terms, fault_of, finish, ice_of, run,
};
use core::ffi::{CStr, c_char};
use ricemath_helmholtz::{
    AncillaryTerm, Error, Float, WaterConductivityCritical, ancillary,
    uncertain::{Propagated, UncertainError},
    water_conductivity, water_conductivity_enhanced, water_melting, water_viscosity,
    water_viscosity_enhanced,
};

/// A standard deviation is negative, infinite or NaN. The code has the position of the input.
pub const RM_HELMHOLTZ_BAD_STD_DEV: i32 = 7;
/// The correlation table is not valid.
pub const RM_HELMHOLTZ_BAD_CORRELATION: i32 = 8;
/// The only output is unavailable (a jump leaves no output).
pub const RM_HELMHOLTZ_UNAVAILABLE: i32 = 9;

/// Note kind 1: a limit or a nearby seam is within the range of the uncertainty.
pub const RM_HELMHOLTZ_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind 2: the output is not available; value and `std_dev` are NaN.
pub const RM_HELMHOLTZ_NOTE_UNAVAILABLE: i32 = 2;

/// C layout of `rm_measured_out` and `rm_measured_out_f32`: value, standard deviation, note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value: the bits of the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Gives a static text for a note. The text has no input name: the position is in the note.
///
/// # Safety
///
/// Always safe to call. The text is static, NUL-terminated and must not be freed.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_note_text(note: i32) -> *const c_char {
    let text: &'static CStr = if note == 0 {
        c"no note"
    } else {
        match note.rem_euclid(256) {
            RM_HELMHOLTZ_NOTE_NEAR_LIMIT => {
                c"near_limit: the value plus or minus 2 standard deviations leaves the range of the input, or a seam is near"
            }
            RM_HELMHOLTZ_NOTE_UNAVAILABLE => {
                c"unavailable: a jump of the formula leaves no value for this output"
            }
            _ => c"unknown note",
        }
    };
    text.as_ptr()
}

/// The pointers of one propagate call.
#[derive(Clone, Copy)]
struct Io<T> {
    value: *const T,
    std_dev: *const T,
    correlation: *const T,
    out: *mut RmMeasuredOut<T>,
    out_grad: *mut T,
}

fn null_fault(field: &'static str) -> Fault {
    Fault::new(RM_HELMHOLTZ_NULL_POINTER, field, "the pointer is null")
}

fn uncertain_fault(e: UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => {
            let f = Fault::new(
                RM_HELMHOLTZ_BAD_STD_DEV,
                "std_dev",
                "std_dev is negative, infinite or NaN",
            );
            names
                .iter()
                .position(|n| *n == input)
                .map_or(f, |k| f.at(k))
        }
        UncertainError::BadCorrelation { reason } => {
            Fault::new(RM_HELMHOLTZ_BAD_CORRELATION, "correlation", reason)
        }
        UncertainError::Unavailable(u) => Fault::new(RM_HELMHOLTZ_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(p) => fault_of(&p, names),
        _ => Fault::new(RM_HELMHOLTZ_UNKNOWN_ERROR, "", "unknown error"),
    }
}

/// Validates, evaluates and writes. Nothing is written before the last step.
unsafe fn drive<T: Float, const N: usize>(
    names: &[&str],
    io: Io<T>,
    plain: impl FnOnce([T; N]) -> Result<T, Error>,
    wide: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<Propagated<f64, N>, UncertainError>,
) -> Result<(), Fault> {
    if io.value.is_null() {
        return Err(null_fault("value"));
    }
    if io.std_dev.is_null() {
        return Err(null_fault("std_dev"));
    }
    if io.out.is_null() {
        return Err(null_fault("out"));
    }
    // SAFETY: the caller gives N readable, aligned entries behind `value`.
    let xs = unsafe { core::slice::from_raw_parts(io.value, N) };
    // SAFETY: the caller gives N readable, aligned entries behind `std_dev`.
    let ss = unsafe { core::slice::from_raw_parts(io.std_dev, N) };
    let x: [T; N] = core::array::from_fn(|i| xs.get(i).copied().unwrap_or(T::ZERO));
    let s: [T; N] = core::array::from_fn(|i| ss.get(i).copied().unwrap_or(T::ZERO));
    for (k, u) in s.iter().enumerate() {
        if !(*u >= T::ZERO && *u <= T::MAX) {
            return Err(Fault::new(
                RM_HELMHOLTZ_BAD_STD_DEV,
                "std_dev",
                "std_dev is negative, infinite or NaN",
            )
            .at(k));
        }
    }
    let table = if io.correlation.is_null() {
        None
    } else {
        // SAFETY: the caller gives N * N readable, aligned entries behind `correlation`.
        let cs = unsafe { core::slice::from_raw_parts(io.correlation, N * N) };
        Some(core::array::from_fn::<[f64; N], N, _>(|i| {
            core::array::from_fn(|j| cs.get(i * N + j).map_or(0.0, |v| v.to_f64()))
        }))
    };
    let value = plain(x).map_err(|e| fault_of(&e, names))?;
    let r = wide(x.map(T::to_f64), s.map(T::to_f64), table.as_ref())
        .map_err(|e| uncertain_fault(e, names))?;
    // The only kind of warning is near_limit; its note has the position of the named input.
    let note = r.output.warning.map_or(0, |w| {
        let pos = names
            .iter()
            .position(|n| *n == w.input)
            .and_then(|k| i32::try_from(k + 1).ok())
            .unwrap_or(0);
        RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256 * pos
    });
    let result = RmMeasuredOut {
        value,
        std_dev: T::from_f64(r.output.std_dev),
        note,
    };
    // SAFETY: `out` is not null, aligned and writable for one record; nothing failed after this.
    unsafe { io.out.write(result) };
    if !io.out_grad.is_null() {
        for (k, g) in r.gradient.iter().enumerate() {
            // SAFETY: `out_grad` is writable for N entries.
            let p = unsafe { io.out_grad.add(k) };
            // SAFETY: `p` is inside the N entries.
            unsafe { p.write(T::from_f64(*g)) };
        }
    }
    Ok(())
}

macro_rules! docs {
    ($name:expr) => {
        concat!(
            "Propagates the uncertainty of `",
            $name,
            "`. Pass `value` and `std_dev` with one entry per measured input, an optional \
row-major `correlation` table, one `out` record and an optional `out_grad` (output by input). \
Output memory changes only when the call returns 0. Returns 0, or a status of the plain API, \
or 7 (std_dev), 8 (correlation), 9 (unavailable).\n\n# Safety\n\nNon-null pointers must be \
aligned and valid for their arrays; `out` must not overlap the inputs. `detail` is null or \
valid for one write."
        )
    };
}

macro_rules! scalar_exports {
    ($f64n:ident, $f32n:ident; $n:literal; [$($nm:literal),*]; $plain:expr; $prop:path) => {
        scalar_exports!(@one $f64n, f64; $n; [$($nm),*]; $plain; $prop);
        scalar_exports!(@one $f32n, f32; $n; [$($nm),*]; $plain; $prop);
    };
    (@one $name:ident, $t:ty; $n:literal; [$($nm:literal),*]; $plain:expr; $prop:path) => {
        #[doc = docs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t, std_dev: *const $t, correlation: *const $t,
            out: *mut RmMeasuredOut<$t>, out_grad: *mut $t, detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let io = Io { value, std_dev, correlation, out, out_grad };
            let result = run(|| {
                // SAFETY: the contract of the export is the contract of `drive`.
                unsafe { drive::<$t, $n>(&[$($nm),*], io, $plain, |x, s, c| $prop(x, s, c)) }
            });
            // SAFETY: `detail` follows the contract of the export.
            unsafe { finish(result, detail) }
        }
    };
}

scalar_exports!(rm_helmholtz_water_viscosity_propagate, rm_helmholtz_water_viscosity_propagate_f32; 2;
    ["t", "rho"]; |[t, rho]| water_viscosity(t, rho);
    water_viscosity::water_viscosity_propagate);
scalar_exports!(rm_helmholtz_water_viscosity_enhanced_propagate, rm_helmholtz_water_viscosity_enhanced_propagate_f32; 4;
    ["t", "rho", "drho_dp", "drho_dp_ref"];
    |[t, rho, a, b]| water_viscosity_enhanced(t, rho, a, b);
    water_viscosity::water_viscosity_enhanced_propagate);
scalar_exports!(rm_helmholtz_water_conductivity_propagate, rm_helmholtz_water_conductivity_propagate_f32; 2;
    ["t", "rho"]; |[t, rho]| water_conductivity(t, rho);
    water_conductivity::water_conductivity_propagate);
scalar_exports!(rm_helmholtz_water_conductivity_enhanced_propagate, rm_helmholtz_water_conductivity_enhanced_propagate_f32; 7;
    ["t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"];
    |[t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref]| water_conductivity_enhanced(
        t, rho, &WaterConductivityCritical { cp, cv, viscosity, drho_dp, drho_dp_ref });
    water_conductivity::water_conductivity_enhanced_propagate);
scalar_exports!(rm_helmholtz_sublimation_pressure_propagate, rm_helmholtz_sublimation_pressure_propagate_f32; 1;
    ["t"]; |[t]| water_melting::sublimation_pressure(t);
    water_melting::sublimation_pressure_propagate);

macro_rules! melting_export {
    ($name:ident, $t:ty) => {
        #[doc = docs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ice: i32,
            value: *const $t,
            std_dev: *const $t,
            correlation: *const $t,
            out: *mut RmMeasuredOut<$t>,
            out_grad: *mut $t,
            detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let io = Io {
                value,
                std_dev,
                correlation,
                out,
                out_grad,
            };
            let result = run(|| {
                let form = ice_of(ice)?;
                // SAFETY: the contract of the export is the contract of `drive`.
                unsafe {
                    drive::<$t, 1>(
                        &["t"],
                        io,
                        |[t]| water_melting::melting_pressure(form, t),
                        |x, s, c| water_melting::melting_pressure_propagate(form, x, s, c),
                    )
                }
            });
            // SAFETY: `detail` follows the contract of the export.
            unsafe { finish(result, detail) }
        }
    };
}
melting_export!(rm_helmholtz_melting_pressure_propagate, f64);
melting_export!(rm_helmholtz_melting_pressure_propagate_f32, f32);

macro_rules! ancillary_exports {
    ($f64n:ident, $f32n:ident; [$($crit:ident),*]; $plain:path; $prop:path) => {
        ancillary_exports!(@one $f64n, f64; [$($crit),*]; $plain; $prop);
        ancillary_exports!(@one $f32n, f32; [$($crit),*]; $plain; $prop);
    };
    (@one $name:ident, $t:ty; [$($crit:ident),*]; $plain:path; $prop:path) => {
        #[doc = docs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            terms: *const RmHelmholtzAncillaryTerm<$t>, terms_len: usize, t_crit: $t, $($crit: $t,)*
            value: *const $t, std_dev: *const $t, correlation: *const $t,
            out: *mut RmMeasuredOut<$t>, out_grad: *mut $t, detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let io = Io { value, std_dev, correlation, out, out_grad };
            let result = run(|| {
                let zero = AncillaryTerm { n: <$t as Float>::ZERO, t: <$t as Float>::ONE };
                let mut buf = [zero; super::RM_HELMHOLTZ_MAX_TERMS];
                // SAFETY: `terms` is valid for `terms_len` entries or null.
                let list = unsafe { copy_terms(terms, terms_len, &mut buf, "terms") }?;
                let zero_wide = AncillaryTerm { n: 0.0_f64, t: 1.0_f64 };
                let wide_buf: [AncillaryTerm<f64>; super::RM_HELMHOLTZ_MAX_TERMS] =
                    core::array::from_fn(|i| list.get(i).map_or(zero_wide, |a| AncillaryTerm {
                        n: Float::to_f64(a.n), t: Float::to_f64(a.t) }));
                let wide_list = wide_buf.get(..list.len()).unwrap_or(&[]);
                // SAFETY: the contract of the export is the contract of `drive`.
                unsafe {
                    drive::<$t, 1>(&["t"], io,
                        |[t]| $plain(list, t_crit, $($crit,)* t),
                        |x, s, c| $prop(wide_list, Float::to_f64(t_crit), $(Float::to_f64($crit),)* x, s, c))
                }
            });
            // SAFETY: `detail` follows the contract of the export.
            unsafe { finish(result, detail) }
        }
    };
}
ancillary_exports!(rm_helmholtz_ancillary_pressure_propagate, rm_helmholtz_ancillary_pressure_propagate_f32;
    [p_crit]; ancillary::ancillary_pressure; ancillary::ancillary_pressure_propagate);
ancillary_exports!(rm_helmholtz_ancillary_pressure_dt_propagate, rm_helmholtz_ancillary_pressure_dt_propagate_f32;
    [p_crit]; ancillary::ancillary_pressure_dt; ancillary::ancillary_pressure_dt_propagate);
ancillary_exports!(rm_helmholtz_ancillary_liquid_density_propagate, rm_helmholtz_ancillary_liquid_density_propagate_f32;
    [rho_crit]; ancillary::ancillary_liquid_density; ancillary::ancillary_liquid_density_propagate);
ancillary_exports!(rm_helmholtz_ancillary_liquid_density_dt_propagate, rm_helmholtz_ancillary_liquid_density_dt_propagate_f32;
    [rho_crit]; ancillary::ancillary_liquid_density_dt; ancillary::ancillary_liquid_density_dt_propagate);
ancillary_exports!(rm_helmholtz_ancillary_vapor_density_propagate, rm_helmholtz_ancillary_vapor_density_propagate_f32;
    [rho_crit]; ancillary::ancillary_vapor_density; ancillary::ancillary_vapor_density_propagate);
ancillary_exports!(rm_helmholtz_ancillary_vapor_density_dt_propagate, rm_helmholtz_ancillary_vapor_density_dt_propagate_f32;
    [rho_crit]; ancillary::ancillary_vapor_density_dt; ancillary::ancillary_vapor_density_dt_propagate);
ancillary_exports!(rm_helmholtz_surface_tension_propagate, rm_helmholtz_surface_tension_propagate_f32;
    []; ancillary::surface_tension; ancillary::surface_tension_propagate);
ancillary_exports!(rm_helmholtz_surface_tension_dt_propagate, rm_helmholtz_surface_tension_dt_propagate_f32;
    []; ancillary::surface_tension_dt; ancillary::surface_tension_dt_propagate);

// ---- Measured calls: `rm_helmholtz_<name>_u` and `rm_helmholtz_<name>_f32_u` ----

/// C layout of `rm_measured` and `rm_measured_f32`: value, standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// C layout of `rm_helmholtz_water_conductivity_critical_u` (and `_f32_u`): measured fields.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHelmholtzWaterConductivityCriticalU<T> {
    /// Isobaric heat capacity.
    pub cp: RmMeasured<T>,
    /// Isochoric heat capacity.
    pub cv: RmMeasured<T>,
    /// Viscosity.
    pub viscosity: RmMeasured<T>,
    /// Slope of the density with the pressure.
    pub drho_dp: RmMeasured<T>,
    /// Reference slope of the density with the pressure.
    pub drho_dp_ref: RmMeasured<T>,
}

macro_rules! mdocs {
    ($name:expr) => {
        concat!(
            "Measured call `",
            $name,
            "`: the plain argument order, each real input a measured input, one measured output. \
Callers must inspect `out->note`. Output memory changes only when the call returns 0. A \
null `out` returns the null-pointer status.\n\n# Safety\n\nNon-null pointers must be aligned \
and valid; `detail` is null or valid for one write."
        )
    };
}

macro_rules! measured_scalar {
    ($name:ident, $prop:ident, $t:ty; $($m:ident),+) => {
        #[doc = mdocs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($m: RmMeasured<$t>,)+
            out: *mut RmMeasuredOut<$t>, detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let value = [$($m.value),+];
            let std_dev = [$($m.std_dev),+];
            // SAFETY: local arrays are valid; `out` and `detail` follow the contract of the export.
            unsafe { $prop(value.as_ptr(), std_dev.as_ptr(), ptr_null(), out, core::ptr::null_mut(), detail) }
        }
    };
}

const fn ptr_null<T>() -> *const T {
    core::ptr::null()
}

measured_scalar!(rm_helmholtz_water_viscosity_u, rm_helmholtz_water_viscosity_propagate, f64; t, rho);
measured_scalar!(rm_helmholtz_water_viscosity_f32_u, rm_helmholtz_water_viscosity_propagate_f32, f32; t, rho);
measured_scalar!(rm_helmholtz_water_viscosity_enhanced_u, rm_helmholtz_water_viscosity_enhanced_propagate, f64; t, rho, drho_dp, drho_dp_ref);
measured_scalar!(rm_helmholtz_water_viscosity_enhanced_f32_u, rm_helmholtz_water_viscosity_enhanced_propagate_f32, f32; t, rho, drho_dp, drho_dp_ref);
measured_scalar!(rm_helmholtz_water_conductivity_u, rm_helmholtz_water_conductivity_propagate, f64; t, rho);
measured_scalar!(rm_helmholtz_water_conductivity_f32_u, rm_helmholtz_water_conductivity_propagate_f32, f32; t, rho);
measured_scalar!(rm_helmholtz_sublimation_pressure_u, rm_helmholtz_sublimation_pressure_propagate, f64; t);
measured_scalar!(rm_helmholtz_sublimation_pressure_f32_u, rm_helmholtz_sublimation_pressure_propagate_f32, f32; t);

macro_rules! measured_melting {
    ($name:ident, $prop:ident, $t:ty) => {
        #[doc = mdocs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ice: i32,
            t: RmMeasured<$t>,
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let (value, std_dev) = ([t.value], [t.std_dev]);
            // SAFETY: local arrays are valid; `out` and `detail` follow the contract of the export.
            unsafe {
                $prop(
                    ice,
                    value.as_ptr(),
                    std_dev.as_ptr(),
                    ptr_null(),
                    out,
                    core::ptr::null_mut(),
                    detail,
                )
            }
        }
    };
}
measured_melting!(
    rm_helmholtz_melting_pressure_u,
    rm_helmholtz_melting_pressure_propagate,
    f64
);
measured_melting!(
    rm_helmholtz_melting_pressure_f32_u,
    rm_helmholtz_melting_pressure_propagate_f32,
    f32
);

macro_rules! measured_conductivity {
    ($name:ident, $prop:ident, $t:ty) => {
        #[doc = mdocs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            t: RmMeasured<$t>,
            rho: RmMeasured<$t>,
            critical: *const RmHelmholtzWaterConductivityCriticalU<$t>,
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            if critical.is_null() {
                let result = run(|| Err::<(), Fault>(null_fault("critical")));
                // SAFETY: `detail` follows the contract of the export.
                return unsafe { finish(result, detail) };
            }
            // SAFETY: `critical` is not null and valid for one read by the contract.
            let c = unsafe { critical.read() };
            let m = [t, rho, c.cp, c.cv, c.viscosity, c.drho_dp, c.drho_dp_ref];
            let value = m.map(|x| x.value);
            let std_dev = m.map(|x| x.std_dev);
            // SAFETY: local arrays are valid; `out` and `detail` follow the contract of the export.
            unsafe {
                $prop(
                    value.as_ptr(),
                    std_dev.as_ptr(),
                    ptr_null(),
                    out,
                    core::ptr::null_mut(),
                    detail,
                )
            }
        }
    };
}
measured_conductivity!(
    rm_helmholtz_water_conductivity_enhanced_u,
    rm_helmholtz_water_conductivity_enhanced_propagate,
    f64
);
measured_conductivity!(
    rm_helmholtz_water_conductivity_enhanced_f32_u,
    rm_helmholtz_water_conductivity_enhanced_propagate_f32,
    f32
);

macro_rules! measured_ancillary {
    ($name:ident, $prop:ident, $t:ty; [$($crit:ident),*]) => {
        #[doc = mdocs!(stringify!($name))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            terms: *const RmHelmholtzAncillaryTerm<$t>, terms_len: usize, t_crit: $t, $($crit: $t,)*
            t: RmMeasured<$t>,
            out: *mut RmMeasuredOut<$t>, detail: *mut RmHelmholtzErrorDetail,
        ) -> i32 {
            let (value, std_dev) = ([t.value], [t.std_dev]);
            // SAFETY: local arrays are valid; other pointers follow the contract of the export.
            unsafe {
                $prop(terms, terms_len, t_crit, $($crit,)* value.as_ptr(), std_dev.as_ptr(),
                    ptr_null(), out, core::ptr::null_mut(), detail)
            }
        }
    };
}
measured_ancillary!(rm_helmholtz_ancillary_pressure_u, rm_helmholtz_ancillary_pressure_propagate, f64; [p_crit]);
measured_ancillary!(rm_helmholtz_ancillary_pressure_f32_u, rm_helmholtz_ancillary_pressure_propagate_f32, f32; [p_crit]);
measured_ancillary!(rm_helmholtz_ancillary_pressure_dt_u, rm_helmholtz_ancillary_pressure_dt_propagate, f64; [p_crit]);
measured_ancillary!(rm_helmholtz_ancillary_pressure_dt_f32_u, rm_helmholtz_ancillary_pressure_dt_propagate_f32, f32; [p_crit]);
measured_ancillary!(rm_helmholtz_ancillary_liquid_density_u, rm_helmholtz_ancillary_liquid_density_propagate, f64; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_liquid_density_f32_u, rm_helmholtz_ancillary_liquid_density_propagate_f32, f32; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_liquid_density_dt_u, rm_helmholtz_ancillary_liquid_density_dt_propagate, f64; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_liquid_density_dt_f32_u, rm_helmholtz_ancillary_liquid_density_dt_propagate_f32, f32; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_vapor_density_u, rm_helmholtz_ancillary_vapor_density_propagate, f64; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_vapor_density_f32_u, rm_helmholtz_ancillary_vapor_density_propagate_f32, f32; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_vapor_density_dt_u, rm_helmholtz_ancillary_vapor_density_dt_propagate, f64; [rho_crit]);
measured_ancillary!(rm_helmholtz_ancillary_vapor_density_dt_f32_u, rm_helmholtz_ancillary_vapor_density_dt_propagate_f32, f32; [rho_crit]);
measured_ancillary!(rm_helmholtz_surface_tension_u, rm_helmholtz_surface_tension_propagate, f64; []);
measured_ancillary!(rm_helmholtz_surface_tension_f32_u, rm_helmholtz_surface_tension_propagate_f32, f32; []);
measured_ancillary!(rm_helmholtz_surface_tension_dt_u, rm_helmholtz_surface_tension_dt_propagate, f64; []);
measured_ancillary!(rm_helmholtz_surface_tension_dt_f32_u, rm_helmholtz_surface_tension_dt_propagate_f32, f32; []);
