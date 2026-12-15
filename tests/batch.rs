//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::ancillary_set;
use ricemath_helmholtz::ancillary::{ancillary_liquid_density, surface_tension};
#[cfg(feature = "simd")]
use ricemath_helmholtz::batch::force_scalar_kernel;
use ricemath_helmholtz::batch::{
    BatchError, ancillary_liquid_density_batch, batch_kernel, surface_tension_batch,
};
use ricemath_helmholtz::{AncillaryTerm, Error, Float};

type Lane<T> = Result<T, Error>;

fn same<T: Float>(a: Lane<T>, b: Lane<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

fn unset<T: Float>(n: usize) -> Vec<Lane<T>> {
    vec![Err(Error::NoValue { reason: "unset" }); n]
}

// Run both batch functions on `t` and compare each lane with the scalar function.
fn check<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: &[T]) {
    // With the feature: first the forced scalar kernel, then the selected kernel.
    #[cfg(feature = "simd")]
    {
        force_scalar_kernel(true);
        assert_eq!(batch_kernel(), "scalar");
        check_kernel(terms, t_crit, rho_crit, t);
        force_scalar_kernel(false);
    }
    check_kernel(terms, t_crit, rho_crit, t);
}

fn check_kernel<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: &[T]) {
    let mut out = unset::<T>(t.len());
    ancillary_liquid_density_batch(terms, t_crit, rho_crit, t, &mut out).unwrap();
    for (x, o) in t.iter().zip(&out) {
        let one = ancillary_liquid_density(terms, t_crit, rho_crit, *x);
        assert!(same(*o, one));
    }
    surface_tension_batch(terms, t_crit, t, &mut out).unwrap();
    for (x, o) in t.iter().zip(&out) {
        assert!(same(*o, surface_tension(terms, t_crit, *x)));
    }
}

fn fixture_rows<T: Float>() {
    // replay checks the batch value against the oracle; check() against the scalar bits.
    let report = common::replay::<T, _>("ancillary_liquid_density", |a| {
        let terms = ancillary_set::<T>(a[0].to_f64());
        check(&terms, a[1], a[2], &a[3..4]);
        let mut out = unset::<T>(1);
        ancillary_liquid_density_batch(&terms, a[1], a[2], &a[3..4], &mut out).unwrap();
        out[0]
    });
    assert!(report.counts().0 > 0);
}

#[test]
fn fixture_rows_f64_and_f32() {
    fixture_rows::<f64>();
    fixture_rows::<f32>();
}

fn lane_counts<T: Float>() {
    let (n, t) = (T::from_f64(0.75), T::from_f64(1.25));
    let terms = [AncillaryTerm { n, t }];
    let (tc, rc) = (T::from_f64(400.0), T::from_f64(5000.0));
    for n in [0_u8, 1, 63, 64, 65, 200] {
        let t: Vec<T> = (0..n)
            .map(|i| T::from_f64(40.0 + 1.5 * f64::from(i)))
            .collect();
        check(&terms, tc, rc, &t);
    }
}

#[test]
fn lane_counts_f64_and_f32() {
    lane_counts::<f64>();
    lane_counts::<f32>();
}

fn bad_lane_only<T: Float>() {
    let (n, t) = (T::from_f64(-0.5), T::from_f64(1.0));
    let terms = [AncillaryTerm { n, t }];
    let (tc, rc) = (T::from_f64(400.0), T::from_f64(5000.0));
    for bad in [f64::NAN, f64::INFINITY, -1.0, 500.0] {
        let mut t = vec![T::from_f64(300.0); 70];
        t[66] = T::from_f64(bad);
        check(&terms, tc, rc, &t);
        let mut out = unset::<T>(70);
        ancillary_liquid_density_batch(&terms, tc, rc, &t, &mut out).unwrap();
        assert!(out[66].is_err());
        assert!(out[65].is_ok() && out[67].is_ok());
    }
}

#[test]
fn bad_lane_only_f64_and_f32() {
    bad_lane_only::<f64>();
    bad_lane_only::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let terms = [AncillaryTerm {
        n: -0.5_f64,
        t: 1.0,
    }];
    let t = [300.0_f64; 5];
    for got in [0_usize, 4, 6, 100] {
        let mut out = unset::<f64>(got);
        let want = Err(BatchError::LengthMismatch { expected: 5, got });
        let density = ancillary_liquid_density_batch(&terms, 400.0, 5000.0, &t, &mut out);
        assert_eq!(density, want);
        assert_eq!(surface_tension_batch(&terms, 400.0, &t, &mut out), want);
        assert_eq!(out, unset::<f64>(got));
    }
}

// The kernel that the batch functions must select on this build and processor.
fn selected_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::arch::is_x86_feature_detected!("avx2") {
        return "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    return "neon";
    #[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
    "scalar"
}

// Several terms with fractional exponents, every chunk position, and invalid or overflowing
// lanes among valid ones.
fn mixed_lanes<T: Float>() {
    let term = |n: f64, t: f64| AncillaryTerm {
        n: T::from_f64(n),
        t: T::from_f64(t),
    };
    let terms = [term(1.7, 0.35), term(-0.6, 2.0 / 3.0), term(0.11, 7.3)];
    let (tc, rc) = (T::from_f64(400.0), T::from_f64(5000.0));
    let base: Vec<T> = (0..203_u32)
        .map(|i| T::from_f64(1.0 + 399.0 * f64::from(i) / 202.0))
        .collect();
    check(&terms, tc, rc, &base);
    for at in 0..17 {
        let mut t = base.clone();
        t[at] = T::from_f64(if at % 2 == 0 { -1.0 } else { f64::NAN });
        check(&terms, tc, rc, &t[..17]);
    }
    let big = if T::MANTISSA_DIGITS == 24 {
        3.0e38
    } else {
        1.0e308
    };
    check(&[term(big, 0.5), term(big, 0.5)], tc, rc, &base);
    check(&[], tc, rc, &base);
    check(&[term(1.0, -1.0)], tc, rc, &base);
    check(&terms, tc, T::from_f64(-1.0), &base);
}

#[test]
fn mixed_lanes_f64_and_f32() {
    mixed_lanes::<f64>();
    mixed_lanes::<f32>();
}

#[test]
fn kernel_name_and_display() {
    assert_eq!(batch_kernel(), selected_kernel());
    let e = BatchError::LengthMismatch {
        expected: 5,
        got: 4,
    };
    assert_eq!(e.to_string(), "output length 4 differs from input length 5");
}
