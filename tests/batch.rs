//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::ancillary_set;
use ricemath_helmholtz::ancillary::{ancillary_liquid_density, surface_tension};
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
    let mut out = unset::<T>(t.len());
    ancillary_liquid_density_batch(terms, t_crit, rho_crit, t, &mut out).unwrap();
    for (x, o) in t.iter().zip(&out) {
        assert!(same(
            *o,
            ancillary_liquid_density(terms, t_crit, rho_crit, *x)
        ));
    }
    let mut out = unset::<T>(t.len());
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
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

fn lane_counts<T: Float>() {
    let terms = [AncillaryTerm {
        n: T::from_f64(0.75),
        t: T::from_f64(1.25),
    }];
    let (tc, rc) = (T::from_f64(400.0), T::from_f64(5000.0));
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let t: Vec<T> = (0..n)
            .map(|i| T::from_f64(40.0 + 1.5 * f64::from(u8::try_from(i).unwrap())))
            .collect();
        check(&terms, tc, rc, &t);
    }
}

#[test]
fn lane_counts_f64() {
    lane_counts::<f64>();
}

#[test]
fn lane_counts_f32() {
    lane_counts::<f32>();
}

#[test]
fn bad_lane_only_f64() {
    let terms = [AncillaryTerm {
        n: -0.5_f64,
        t: 1.0,
    }];
    for bad in [f64::NAN, f64::INFINITY, -1.0, 500.0] {
        let mut t = vec![300.0_f64; 70];
        t[66] = bad;
        check(&terms, 400.0, 5000.0, &t);
        let mut out = unset::<f64>(70);
        ancillary_liquid_density_batch(&terms, 400.0, 5000.0, &t, &mut out).unwrap();
        assert!(out[66].is_err());
        assert!(out[65].is_ok() && out[67].is_ok());
    }
}

#[test]
fn length_errors_write_nothing() {
    let terms = [AncillaryTerm {
        n: -0.5_f64,
        t: 1.0,
    }];
    let t = [300.0_f64; 5];
    for len in [0_usize, 4, 6, 100] {
        let mut out = unset::<f64>(len);
        let want = BatchError::LengthMismatch {
            expected: 5,
            got: len,
        };
        assert_eq!(
            ancillary_liquid_density_batch(&terms, 400.0, 5000.0, &t, &mut out),
            Err(want)
        );
        assert_eq!(
            surface_tension_batch(&terms, 400.0, &t, &mut out),
            Err(want)
        );
        assert!(
            out.iter()
                .all(|o| *o == Err(Error::NoValue { reason: "unset" }))
        );
    }
}

#[test]
fn kernel_name_and_display() {
    assert_eq!(batch_kernel(), "scalar");
    let e = BatchError::LengthMismatch {
        expected: 5,
        got: 4,
    };
    assert_eq!(e.to_string(), "output length 4 differs from input length 5");
}
