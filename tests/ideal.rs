//! Tests of the ideal-gas part of the seed: the replay of every fixture row with the routes O,
//! X and P, and properties (exact derivatives, differences, limits).

mod common;

use common::{ideal_data, index};
use ricemath_helmholtz::{Error, Float, Ideal, PlanckEinstein, alpha0};

fn one<T: Float>(a: &[T]) -> Result<T, Error> {
    let data = ideal_data::<T>(a[0].to_f64());
    let d = alpha0(&data.ideal(), a[1], a[2])?;
    Ok(d.to_array()[index(a[3].to_f64())])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("alpha0", one).counts(),
        (456, 6, 444)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("alpha0", one).counts(),
        (456, 6, 444)
    );
}

/// Route P: `a_dt` is exactly 0 and `a_d`, `a_dd` are the exact `1/delta`, `-1/delta^2`; a
/// central difference of `a` in `tau` agrees with `a_t`, and of `a_t` with `a_tt`.
#[test]
fn derivatives_agree_with_differences() {
    let data = ideal_data::<f64>(2.0);
    let ideal = data.ideal();
    for &(dl, tau) in &[(0.5, 0.7), (2.0, 1.3), (1.0, 3.0)] {
        let d = alpha0(&ideal, dl, tau).unwrap();
        assert_eq!(d.a_dt.to_bits(), 0.0_f64.to_bits());
        assert_eq!(d.a_d.to_bits(), (1.0 / dl).to_bits());
        let h = 1e-5;
        let up = alpha0(&ideal, dl, tau + h).unwrap();
        let down = alpha0(&ideal, dl, tau - h).unwrap();
        let fd = (up.a - down.a) / (2.0 * h);
        let fdd = (up.a_t - down.a_t) / (2.0 * h);
        assert!(
            (fd - d.a_t).abs() <= 1e-8 * (1.0 + d.a_t.abs()),
            "{fd} {}",
            d.a_t
        );
        assert!(
            (fdd - d.a_tt).abs() <= 1e-6 * (1.0 + d.a_tt.abs()),
            "{fdd} {}",
            d.a_tt
        );
    }
}

/// Route P: the Planck-Einstein term is `v ln(1 - exp(-x))`: near 0 for large `x` and near
/// `v ln(x)` for small `x`; f32 gives the same limits.
#[test]
fn planck_einstein_limits() {
    let pe = [PlanckEinstein {
        v: 2.0_f32,
        theta: 0.5,
    }];
    let ideal = Ideal {
        a1: 0.0,
        a2: 0.0,
        c: 0.0,
        power: &[],
        planck: &pe,
    };
    let big = alpha0(&ideal, 1.0, 400.0).unwrap();
    assert!(big.a.abs() < 1e-30 && big.a_t.abs() < 1e-30);
    let small = alpha0(&ideal, 1.0, 1e-5).unwrap();
    let want = 2.0 * (0.5e-5_f32).ln();
    assert!(
        (small.a - want).abs() <= 1e-4 * want.abs(),
        "{} {want}",
        small.a
    );
}

/// The input checks name the argument or the field.
#[test]
fn input_checks() {
    let pe = [PlanckEinstein {
        v: 1.0_f64,
        theta: -1.0,
    }];
    let bad = Ideal {
        a1: 0.0,
        a2: 0.0,
        c: 1.0,
        power: &[],
        planck: &pe,
    };
    assert!(matches!(
        alpha0(&bad, 1.0, 1.0),
        Err(Error::InvalidInput { name: "theta", .. })
    ));
    let ideal = Ideal {
        a1: 0.0,
        a2: 0.0,
        c: 1.0,
        power: &[],
        planck: &[],
    };
    assert!(matches!(
        alpha0(&ideal, f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "delta", .. })
    ));
    assert!(matches!(
        alpha0(&ideal, 1.0, -2.0),
        Err(Error::InvalidInput { name: "tau", .. })
    ));
}
