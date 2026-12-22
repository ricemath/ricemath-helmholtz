//! Given generated references of IAPWS R14-08(2011), when evaluated, then they agree within the
//! row tolerance; invalid temperatures give `InvalidInput` named `t`.
use ricemath_helmholtz::water_melting::{
    IceForm, melting_pressure, melting_range, sublimation_pressure,
};
use ricemath_helmholtz::{Error, Float};

fn ice(name: &str) -> IceForm {
    match name {
        "Ih" => IceForm::Ih,
        "III" => IceForm::III,
        "V" => IceForm::V,
        "VI" => IceForm::VI,
        _ => IceForm::VII,
    }
}

fn replay<T: Float + Into<f64>>(text: &str, tol_column: usize) -> usize {
    let mut checked = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        let t = T::from_f64(f[2].parse::<f64>().unwrap());
        if f[3] != "-" {
            let result = if f[0] == "melting_pressure" {
                melting_pressure(ice(f[1]), t)
            } else {
                sublimation_pressure(t)
            };
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "t", .. })),
                "{line}"
            );
            checked += 1;
            continue;
        }
        let o: f64 = f[4].parse().unwrap();
        if o < 1e-30 && std::mem::size_of::<T>() == 4 {
            continue; // f32 subnormal region: no relative accuracy
        }
        let got: f64 = match f[0] {
            "melting_range" => {
                let (lo, hi) = melting_range::<T>(ice(f[1]));
                if f[2] == "0" { lo.into() } else { hi.into() }
            }
            "melting_pressure" => {
                let tol: f64 = f[tol_column].parse().unwrap();
                if tol > 0.05 {
                    continue;
                }
                melting_pressure(ice(f[1]), t).unwrap().into()
            }
            _ => sublimation_pressure(t).unwrap().into(),
        };
        let tol: f64 = f[tol_column].parse().unwrap();
        let bound = if f[0] == "melting_range" {
            1e-6 * o
        } else {
            tol * o
        };
        assert!((got - o).abs() <= bound, "{line}: got {got}");
        checked += 1;
    }
    checked
}

#[test]
fn f64_rows_match_the_generator() {
    assert!(replay::<f64>(include_str!("data/water_melting.tsv"), 5) > 70);
}

#[test]
fn f32_rows_match_within_their_bound() {
    assert!(replay::<f32>(include_str!("data/water_melting.tsv"), 6) > 40);
}

#[test]
fn program_verification_values_of_table_3() {
    let cases = [
        (IceForm::Ih, 260.0, 138.268e6),
        (IceForm::III, 254.0, 268.685e6),
        (IceForm::V, 265.0, 479.640e6),
        (IceForm::VI, 320.0, 1356.76e6),
        (IceForm::VII, 550.0, 6308.71e6),
    ];
    for (form, t, p) in cases {
        let got = melting_pressure::<f64>(form, t).unwrap();
        assert!((got / p - 1.0).abs() < 1e-5, "{form:?}: {got}");
    }
    let s = sublimation_pressure::<f64>(230.0).unwrap();
    assert!((s / 8.94735 - 1.0).abs() < 1e-5, "{s}");
}

#[test]
fn shared_temperature_needs_the_ice_form() {
    // 251.165 K is the ice Ih - III - liquid triple point: both curves agree there.
    let ih = melting_pressure::<f64>(IceForm::Ih, 251.165).unwrap();
    let iii = melting_pressure::<f64>(IceForm::III, 251.165).unwrap();
    assert!((ih / iii - 1.0).abs() < 1e-5, "{ih} {iii}");
    // A form is invalid outside its own range even when another form covers it.
    assert!(matches!(
        melting_pressure::<f64>(IceForm::III, 260.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        melting_pressure::<f64>(IceForm::VII, 300.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

#[test]
fn sublimation_range_ends_are_valid_and_outside_is_not() {
    assert!(sublimation_pressure::<f64>(50.0).is_ok());
    let p = sublimation_pressure::<f64>(273.16).unwrap();
    assert!((p / 611.657 - 1.0).abs() < 1e-5, "{p}");
    assert!(sublimation_pressure::<f64>(273.17).is_err());
}
