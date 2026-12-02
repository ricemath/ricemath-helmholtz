//! Oracle replay and independent properties for ancillary slopes.
mod common;
use ricemath_helmholtz::ancillary::{
    ancillary_liquid_density, ancillary_liquid_density_dt, ancillary_pressure,
    ancillary_pressure_dt, ancillary_vapor_density, ancillary_vapor_density_dt, surface_tension,
    surface_tension_dt,
};
use ricemath_helmholtz::{AncillaryTerm, Error, Float};

const KINDS: [&str; 5] = [
    "surface_tension",
    "surface_tension_dt",
    "ancillary_pressure_dt",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density_dt",
];
#[test]
fn oracle_and_route_x_f64_and_f32() {
    macro_rules! replay {
        ($scalar:ty, $text:expr) => {{
            type T = $scalar;
            let terms = |code: f64| -> Vec<AncillaryTerm<T>> {
                if code <= 3.0 {
                    return common::ancillary_set(code);
                }
                let pairs: &[(f64, f64)] = match code {
                    4.0 => &[(0.125, 1.25), (-0.03125, 2.5)],
                    5.0 => &[(0.25, 0.75)],
                    6.0 => &[(f64::NAN, 0.0)],
                    7.0 => &[(1.0, 0.0)],
                    _ => &[],
                };
                pairs
                    .iter()
                    .map(|&(n, t)| AncillaryTerm {
                        n: T::from_f64(n),
                        t: T::from_f64(t),
                    })
                    .collect()
            };
            let call = |kind: &str,
                        terms: &[AncillaryTerm<T>],
                        tc: T,
                        xc: T,
                        t: T|
             -> Result<T, Error> {
                match kind {
                    "surface_tension" => surface_tension(terms, tc, t),
                    "surface_tension_dt" => surface_tension_dt(terms, tc, t),
                    "ancillary_pressure_dt" => ancillary_pressure_dt(terms, tc, xc, t),
                    "ancillary_liquid_density_dt" => ancillary_liquid_density_dt(terms, tc, xc, t),
                    "ancillary_vapor_density_dt" => ancillary_vapor_density_dt(terms, tc, xc, t),
                    _ => panic!("unknown function {kind}"),
                }
            };
            let mut counts = [0; 5];
            for line in $text.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let row: Vec<_> = line.split('\t').collect();
                let args: Vec<_> = row[1..5]
                    .iter()
                    .map(|s| T::from_f64(s.parse().unwrap()))
                    .collect();
                let result = call(row[0], &terms(args[0].to_f64()), args[1], args[2], args[3]);
                match (row[8], result) {
                    ("-", Ok(got)) => {
                        let o: f64 = row[9].parse().unwrap();
                        let scale: f64 = row[10].parse().unwrap();
                        let k: f64 = row[11].parse().unwrap();
                        assert!(
                            (got.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                            "{line}: {got:?}"
                        );
                        if row[12] != "-" {
                            let x: f64 = row[12].parse().unwrap();
                            assert!((x - o).abs() <= 1e-9 * scale, "route X: {line}");
                        }
                    }
                    ("NoValue", Err(Error::NoValue { .. })) => {}
                    (want, Err(Error::InvalidInput { name, .. })) => {
                        assert_eq!(want, format!("InvalidInput:{name}"));
                    }
                    (want, got) => panic!("{want}: {got:?}: {line}"),
                }
                let index = KINDS.iter().position(|&name| name == row[0]).unwrap();
                counts[index] += 1;
            }
            assert!(counts.iter().all(|&count| count >= 40));
        }};
    }
    replay!(f64, include_str!("data/ancillary_slopes.tsv"));
    replay!(f32, include_str!("data/ancillary_slopes_f32.tsv"));
    type T = f64;
    let terms = |code: f64| -> Vec<AncillaryTerm<T>> {
        if code <= 3.0 {
            return common::ancillary_set(code);
        }
        let pairs: &[(f64, f64)] = match code {
            4.0 => &[(0.125, 1.25), (-0.03125, 2.5)],
            5.0 => &[(0.25, 0.75)],
            6.0 => &[(f64::NAN, 0.0)],
            7.0 => &[(1.0, 0.0)],
            _ => &[],
        };
        pairs
            .iter()
            .map(|&(n, t)| AncillaryTerm {
                n: T::from_f64(n),
                t: T::from_f64(t),
            })
            .collect()
    };
    let call = |kind: &str, terms: &[AncillaryTerm<T>], tc: T, xc: T, t: T| -> Result<T, Error> {
        match kind {
            "surface_tension" => surface_tension(terms, tc, t),
            "surface_tension_dt" => surface_tension_dt(terms, tc, t),
            "ancillary_pressure_dt" => ancillary_pressure_dt(terms, tc, xc, t),
            "ancillary_liquid_density_dt" => ancillary_liquid_density_dt(terms, tc, xc, t),
            "ancillary_vapor_density_dt" => ancillary_vapor_density_dt(terms, tc, xc, t),
            _ => panic!("unknown function {kind}"),
        }
    };
    for code in 1..=5 {
        let ts = terms(f64::from(code));
        for t in [120.0, 250.0, 396.0] {
            let h = t * 1e-5;
            let values = |x| {
                [
                    surface_tension(&ts, 400.0, x),
                    ancillary_pressure(&ts, 400.0, 5000.0, x),
                    ancillary_liquid_density(&ts, 400.0, 5000.0, x),
                    ancillary_vapor_density(&ts, 400.0, 5000.0, x),
                ]
            };
            for ((plus, minus), kind) in values(t + h)
                .into_iter()
                .zip(values(t - h))
                .zip(&KINDS[1..])
            {
                let diff = (plus.unwrap() - minus.unwrap()) / (2.0 * h);
                let slope = call(kind, &ts, 400.0, 5000.0, t).unwrap();
                assert!((diff - slope).abs() <= 1e-6 * slope.abs().max(1e-12));
            }
        }
        assert_eq!(
            surface_tension(&ts, 400.0, 400.0).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
    }
    let ts = terms(5.0);
    let slope = surface_tension_dt(&ts, 400.0, 300.0).unwrap();
    assert!((slope - (-0.25 * 0.75 * 0.25_f64.powf(-0.25) / 400.0)).abs() < 1e-18);
    assert!(matches!(
        surface_tension_dt(&ts, 400.0, 400.0),
        Err(Error::NoValue { .. })
    ));
}
