//! Automatic saturation starts: independent reference replay and composition identities.
mod common;

use common::{ancillary_set, fluid_data, index};
use ricemath_helmholtz::saturation_p::{ancillary_temperature, saturation_p_from_ancillary};
use ricemath_helmholtz::{
    Error, Float, ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density,
    saturation_p,
};

fn replay<T: Float>(text: &str) {
    let mut fits = [1.0, 2.0, 3.0].map(ancillary_set::<T>);
    let (mut rows, mut errors, mut x_rows) = (0, 0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 12);
        let num = |i: usize| fields[i].parse::<f64>().unwrap();
        fits[1] = ancillary_set::<T>(2.0);
        for term in &mut fits[1] {
            // Generated caller-fit coefficients are rounded to f32 for both precisions.
            let rounded: f32 = (term.n.to_f64() * num(5)).to_string().parse().unwrap();
            term.n = T::from_f64(f64::from(rounded));
        }
        let data = fluid_data::<T>(num(1));
        let f = data.fluid();
        let (p, low) = (T::from_f64(num(3)), T::from_f64(num(4)));
        let result = if fields[0] == "ancillary_temperature" {
            ancillary_temperature(&fits[0], f.t_crit, f.p_crit, low, p)
        } else {
            assert_eq!(fields[0], "saturation_p_from_ancillary");
            saturation_p_from_ancillary(&f, &fits[0], &fits[1], &fits[2], low, p)
                .map(|s| [s.t, s.rho_l, s.rho_v][index(num(6))])
        };
        if fields[7] == "-" {
            let got = result.unwrap().to_f64();
            let bound = num(10) * T::EPSILON.to_f64() * num(9);
            assert!(
                (got - num(8)).abs() <= bound,
                "{line}: got {got}, bound {bound}"
            );
            x_rows += 1;
            assert!((got - num(11)).abs() <= bound + (num(11) - num(8)).abs());
            let t0 = ancillary_temperature(&fits[0], f.t_crit, f.p_crit, low, p).unwrap();
            let back = ancillary_pressure(&fits[0], f.t_crit, f.p_crit, t0).unwrap();
            assert!((back / p - T::ONE).abs() <= T::from_f64(128.0) * T::EPSILON);
            if fields[0] == "saturation_p_from_ancillary" {
                let rl = ancillary_liquid_density(&fits[1], f.t_crit, f.rho_crit, t0).unwrap();
                let rv = ancillary_vapor_density(&fits[2], f.t_crit, f.rho_crit, t0).unwrap();
                let explicit = saturation_p(&f, p, t0, rl, rv).unwrap();
                let automatic =
                    saturation_p_from_ancillary(&f, &fits[0], &fits[1], &fits[2], low, p).unwrap();
                assert_eq!(automatic, explicit);
            }
        } else {
            errors += 1;
            match fields[7].strip_prefix("InvalidInput:") {
                Some(want) => assert!(
                    matches!(result, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}: {result:?}"
                ),
                None => assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                ),
            }
        }
        rows += 1;
    }
    assert_eq!((rows, errors, x_rows), (72, 16, 56));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/saturation_auto.tsv"));
    let report = common::replay::<f64, _>("ancillary_pressure", |a| {
        ancillary_pressure(&ancillary_set(a[0].to_f64()), a[1], a[2], a[3])
    });
    assert!(report.counts().0 > 0);
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/saturation_auto_f32.tsv"));
}

#[test]
fn inversion_input_checks_and_lower_endpoint() {
    let terms = ancillary_set::<f64>(1.0);
    let lower = ancillary_pressure(&terms, 400.0, 1e6, 200.0).unwrap();
    let endpoint = ancillary_temperature(&terms, 400.0, 1e6, 200.0, lower).unwrap();
    assert_eq!(endpoint.to_bits(), 200.0_f64.to_bits());
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for (low, p, want) in [(bad, lower, "t_min"), (200.0, bad, "p")] {
            assert!(matches!(
                ancillary_temperature(&terms, 400.0, 1e6, low, p),
                Err(Error::InvalidInput { name, .. }) if name == want
            ));
        }
    }
    let mut bad = terms;
    bad[0].n = f64::NAN;
    assert!(matches!(
        ancillary_temperature(&bad, 0.0, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}
