//! Uncertain forms (`_u`, `_u_f32`, `_propagate`) of the ancillary functions. It replays the
//! rows `anc` of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits).

use ricemath_helmholtz::AncillaryTerm;
use ricemath_helmholtz::ancillary::*;
use ricemath_helmholtz::uncertain::{Measured, UncertainError, WarningKind};

const TERMS: [AncillaryTerm<f64>; 3] = [
    AncillaryTerm { n: -4.0, t: 1.5 },
    AncillaryTerm { n: 1.25, t: 2.5 },
    AncillaryTerm { n: 0.75, t: 1.75 },
];
const TC: f64 = 250.0;
const XC: f64 = 2.0e6;

type Plain = fn(&[AncillaryTerm<f64>], f64, f64, f64) -> Result<f64, ricemath_helmholtz::Error>;
type Unc = fn(
    &[AncillaryTerm<f64>],
    f64,
    f64,
    Measured<f64>,
) -> Result<ricemath_helmholtz::uncertain::Uncertain<f64>, UncertainError>;

fn tension(
    t: &[AncillaryTerm<f64>],
    c: f64,
    _x: f64,
    x: f64,
) -> Result<f64, ricemath_helmholtz::Error> {
    surface_tension(t, c, x)
}
fn tension_dt(
    t: &[AncillaryTerm<f64>],
    c: f64,
    _x: f64,
    x: f64,
) -> Result<f64, ricemath_helmholtz::Error> {
    surface_tension_dt(t, c, x)
}
fn tension_u(
    t: &[AncillaryTerm<f64>],
    c: f64,
    _x: f64,
    m: Measured<f64>,
) -> Result<ricemath_helmholtz::uncertain::Uncertain<f64>, UncertainError> {
    surface_tension_u(t, c, m)
}
fn tension_dt_u(
    t: &[AncillaryTerm<f64>],
    c: f64,
    _x: f64,
    m: Measured<f64>,
) -> Result<ricemath_helmholtz::uncertain::Uncertain<f64>, UncertainError> {
    surface_tension_dt_u(t, c, m)
}

fn all() -> Vec<(&'static str, Plain, Unc)> {
    vec![
        (
            "ancillary_pressure",
            ancillary_pressure::<f64>,
            ancillary_pressure_u,
        ),
        (
            "ancillary_pressure_dt",
            ancillary_pressure_dt::<f64>,
            ancillary_pressure_dt_u,
        ),
        (
            "ancillary_liquid_density",
            ancillary_liquid_density::<f64>,
            ancillary_liquid_density_u,
        ),
        (
            "ancillary_liquid_density_dt",
            ancillary_liquid_density_dt::<f64>,
            ancillary_liquid_density_dt_u,
        ),
        (
            "ancillary_vapor_density",
            ancillary_vapor_density::<f64>,
            ancillary_vapor_density_u,
        ),
        (
            "ancillary_vapor_density_dt",
            ancillary_vapor_density_dt::<f64>,
            ancillary_vapor_density_dt_u,
        ),
        ("surface_tension", tension, tension_u),
        ("surface_tension_dt", tension_dt, tension_dt_u),
    ]
}

// Given the rows `anc`, when replayed, then the std_dev and the gradient agree at 1e-9.
#[test]
fn reference_rows_replay() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("anc\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (t, u, g, want): (f64, f64, f64, f64) = (
            f[2].parse().unwrap(),
            f[3].parse().unwrap(),
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
        );
        let (_, _, unc) = all().into_iter().find(|(n, _, _)| *n == f[1]).unwrap();
        let r = unc(&TERMS, TC, XC, Measured::new(t, u).unwrap()).unwrap();
        assert!(
            (r.std_dev - want).abs() <= 1e-9 * want.abs(),
            "{line}: {}",
            r.std_dev
        );
        let prop = match f[1] {
            "ancillary_pressure" => ancillary_pressure_propagate(&TERMS, TC, XC, [t], [u], None),
            "ancillary_pressure_dt" => {
                ancillary_pressure_dt_propagate(&TERMS, TC, XC, [t], [u], None)
            }
            "ancillary_liquid_density" => {
                ancillary_liquid_density_propagate(&TERMS, TC, XC, [t], [u], None)
            }
            "ancillary_liquid_density_dt" => {
                ancillary_liquid_density_dt_propagate(&TERMS, TC, XC, [t], [u], None)
            }
            "ancillary_vapor_density" => {
                ancillary_vapor_density_propagate(&TERMS, TC, XC, [t], [u], None)
            }
            "ancillary_vapor_density_dt" => {
                ancillary_vapor_density_dt_propagate(&TERMS, TC, XC, [t], [u], None)
            }
            "surface_tension" => surface_tension_propagate(&TERMS, TC, [t], [u], None),
            _ => surface_tension_dt_propagate(&TERMS, TC, [t], [u], None),
        }
        .unwrap();
        assert!(
            (prop.gradient[0] - g).abs() <= 1e-9 * g.abs(),
            "{line}: {}",
            prop.gradient[0]
        );
        rows += 1;
    }
    assert_eq!(rows, 48);
}

// Given any point, when `_u` runs, then the value has the bits of the plain result, and an
// exact input gives std_dev 0.
#[test]
fn value_bits_and_exact_input() {
    for (name, plain, unc) in all() {
        for t in [50.0, 123.456, 200.0, 249.0] {
            let want = plain(&TERMS, TC, XC, t).unwrap();
            let r = unc(&TERMS, TC, XC, Measured::exact(t)).unwrap();
            assert_eq!(r.value.to_bits(), want.to_bits(), "{name}");
            assert_eq!(r.std_dev, 0.0, "{name}");
            assert!(r.warning.is_none());
        }
    }
}

// Given a nominal point within 2 std_dev of a limit, when `_u` runs, then near_limit names t.
#[test]
fn near_limit_warning() {
    let r = ancillary_pressure_u(&TERMS, TC, XC, Measured::new(249.0, 1.0).unwrap()).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "t"));
    let r = ancillary_pressure_u(&TERMS, TC, XC, Measured::new(1.5, 1.0).unwrap()).unwrap();
    assert!(r.warning.is_some());
    let r = ancillary_pressure_u(&TERMS, TC, XC, Measured::new(200.0, 1.0).unwrap()).unwrap();
    assert!(r.warning.is_none());
    // a nominal value outside the range is an error, as in the plain call
    let e = ancillary_pressure_u(&TERMS, TC, XC, Measured::new(251.0, 0.1).unwrap());
    assert!(matches!(e, Err(UncertainError::Plain(_))));
}

// Given a term with exponent below 1, when t = t_crit, then the slope is infinite: exact `_u`
// gives std_dev 0, an uncertain `_u` and any `_propagate` are unavailable.
#[test]
fn no_slope_at_the_critical_temperature() {
    let terms = [AncillaryTerm { n: 1.0_f64, t: 0.5 }];
    let r = ancillary_liquid_density_u(&terms, TC, XC, Measured::exact(TC)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let e = ancillary_liquid_density_u(&terms, TC, XC, Measured::new(TC, 0.1).unwrap());
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = ancillary_liquid_density_propagate(&terms, TC, XC, [TC], [0.0], None);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // one step inside the range the result is normal, with the warning
    let r =
        ancillary_liquid_density_u(&terms, TC, XC, Measured::new(249.9, 0.06).unwrap()).unwrap();
    assert!(r.std_dev.is_finite() && r.warning.is_some());
    // the slope of the `_dt` form is infinite for an exponent below 2
    let terms = [AncillaryTerm { n: 1.0_f64, t: 1.5 }];
    let e = surface_tension_dt_u(&terms, TC, Measured::new(TC, 0.1).unwrap());
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    assert!(surface_tension_u(&terms, TC, Measured::new(TC, 0.1).unwrap()).is_ok());
}

// Given a bad std_dev or a bad correlation table, then the call is refused.
#[test]
fn bad_std_dev_and_correlation() {
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let e = ancillary_pressure_propagate(&TERMS, TC, XC, [200.0], [bad], None);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
        assert!(e.unwrap_err().to_string().contains("std_dev"));
    }
    for bad in [[[2.0]], [[f64::NAN]]] {
        let e = ancillary_pressure_propagate(&TERMS, TC, XC, [200.0], [1.0], Some(&bad));
        assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    }
    let r = ancillary_pressure_propagate(&TERMS, TC, XC, [200.0], [1.0], Some(&[[1.0]])).unwrap();
    assert!(r.output.std_dev > 0.0);
}

// Given the f32 form, then the value has the bits of the plain f32 result.
#[test]
fn f32_forms() {
    let terms = [
        AncillaryTerm {
            n: -4.0_f32,
            t: 1.5,
        },
        AncillaryTerm { n: 1.25, t: 2.5 },
    ];
    let t = Measured::new(200.0_f32, 0.5).unwrap();
    let r = ancillary_pressure_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
    let want = ancillary_pressure(&terms, 250.0_f32, 2.0e6, 200.0).unwrap();
    assert_eq!(r.value.to_bits(), want.to_bits());
    let wide = [
        AncillaryTerm {
            n: -4.0_f64,
            t: 1.5,
        },
        AncillaryTerm { n: 1.25, t: 2.5 },
    ];
    let r64 =
        ancillary_pressure_u(&wide, 250.0, 2.0e6, Measured::new(200.0, 0.5).unwrap()).unwrap();
    assert_eq!(
        r.std_dev,
        <f32 as ricemath_helmholtz::Float>::from_f64(r64.std_dev)
    );
}

// Fixed-seed Monte Carlo through the plain function for 5 functions (one input t, so there
// is no correlation to test here): the std_dev agrees within 3 %.
#[test]
fn monte_carlo_agrees() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut uniform = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (f64::from(u32::try_from(state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let n: i32 = 40000;
    let normals: Vec<f64> = (0..n)
        .map(|_| {
            let (a, b) = (uniform(), uniform());
            libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b)
        })
        .collect();
    for (name, plain, unc) in all()
        .into_iter()
        .step_by(2)
        .take(4)
        .chain(all().into_iter().skip(7))
    {
        let (t0, sd) = (200.0, 2.0);
        let xs: Vec<f64> = normals
            .iter()
            .map(|z| plain(&TERMS, TC, XC, t0 + sd * z).unwrap())
            .collect();
        let mean = xs.iter().sum::<f64>() / f64::from(n);
        let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (f64::from(n) - 1.0);
        let r = unc(&TERMS, TC, XC, Measured::new(t0, sd).unwrap()).unwrap();
        let ratio = r.std_dev / libm::sqrt(var);
        assert!((0.97..1.03).contains(&ratio), "{name}: {ratio}");
    }
}
