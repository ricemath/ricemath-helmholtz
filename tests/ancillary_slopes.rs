//! Oracle replay and independent properties for ancillary slopes.
mod common;
use ricemath_helmholtz::ancillary::{ancillary_liquid_density, ancillary_liquid_density_dt, ancillary_pressure, ancillary_pressure_dt, ancillary_vapor_density, ancillary_vapor_density_dt, surface_tension, surface_tension_dt};
use ricemath_helmholtz::{AncillaryTerm, Error, Float};

fn terms<T: Float>(code: f64) -> Vec<AncillaryTerm<T>> {
    if code <= 3.0 { return common::ancillary_set(code); }
    let pairs: &[(f64, f64)] = match code {
        4.0 => &[(0.125, 1.25), (-0.03125, 2.5)],
        5.0 => &[(0.25, 0.75)],
        6.0 => &[(f64::NAN, 0.0)],
        7.0 => &[(1.0, 0.0)],
        8.0 => &[(f64::MAX, 1.0)],
        _ => &[],
    };
    pairs.iter().map(|&(n,t)| AncillaryTerm { n:T::from_f64(n), t:T::from_f64(t) }).collect()
}
fn call<T: Float>(kind: &str, terms: &[AncillaryTerm<T>], tc: T, xc: T, t: T) -> Result<T, Error> {
    match kind {
        "surface_tension" => surface_tension(terms, tc, t),
        "surface_tension_dt" => surface_tension_dt(terms, tc, t),
        "ancillary_pressure_dt" => ancillary_pressure_dt(terms, tc, xc, t),
        "ancillary_liquid_density_dt" => ancillary_liquid_density_dt(terms, tc, xc, t),
        "ancillary_vapor_density_dt" => ancillary_vapor_density_dt(terms, tc, xc, t),
        _ => panic!("unknown function {kind}"),
    }
}
#[test]
fn central_differences_and_critical_limits() {
    for code in 1..=5 {
        let ts = terms::<f64>(f64::from(code));
        for t in [120.0, 250.0, 396.0] {
            let h = t * 1e-5;
            let values = |x| [surface_tension(&ts,400.0,x), ancillary_pressure(&ts,400.0,5000.0,x), ancillary_liquid_density(&ts,400.0,5000.0,x), ancillary_vapor_density(&ts,400.0,5000.0,x)];
            for ((plus,minus),kind) in values(t+h).into_iter().zip(values(t-h)).zip(["surface_tension_dt", "ancillary_pressure_dt", "ancillary_liquid_density_dt", "ancillary_vapor_density_dt"]) {
                let diff = (plus.unwrap()-minus.unwrap())/(2.0*h);
                let slope = call(kind,&ts,400.0,5000.0,t).unwrap();
                assert!((diff-slope).abs() <= 1e-6*slope.abs().max(1e-12));
            }
        }
        assert_eq!(surface_tension(&ts,400.0,400.0).unwrap().to_bits(),0.0_f64.to_bits());
    }
    let ts = terms::<f64>(5.0);
    let slope = surface_tension_dt(&ts,400.0,300.0).unwrap();
    assert!((slope - (-0.25*0.75*0.25_f64.powf(-0.25)/400.0)).abs() < 1e-18);
    assert!(matches!(surface_tension_dt(&ts,400.0,400.0),Err(Error::NoValue{..})));
}
