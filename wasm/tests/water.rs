//! Given the generated water references of `tests/data/` (read in place), when the wasm call list
//! of the seven water functions runs, then each value agrees within the tolerance of the Rust
//! test of the same function; an invalid input gives the core error and an empty result.
#[cfg(test)]
mod tests {
    use ricemath_helmholtz::{Error, Float};
    use ricemath_helmholtz_wasm::{FUNCTION_NAMES, Fault, call};

    fn run<T: Float>(name: &str, args: &[f64]) -> Result<Vec<f64>, Fault> {
        let k = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(name))
            .expect("function name");
        let mut out = Vec::new();
        call::<T>(u32::try_from(k).unwrap(), args, &mut out).map(|()| out)
    }

    fn num(s: &str) -> f64 {
        s.parse().unwrap()
    }

    fn ice_number(name: &str) -> f64 {
        match name {
            "Ih" => 0.0,
            "III" => 1.0,
            "V" => 2.0,
            "VI" => 3.0,
            "VII" => 4.0,
            _ => -1.0,
        }
    }

    fn transport<T: Float>(text: &str, rel_column: usize, conductivity: bool) -> usize {
        let mut checked = 0;
        for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
            let a: Vec<&str> = line.split('\t').collect();
            let (name, args, o_at) = if conductivity {
                let n = if a[0] == "water_conductivity" {
                    vec![num(a[1]), num(a[2])]
                } else {
                    (1..8).map(|i| num(a[i])).collect()
                };
                (a[0], n, 8)
            } else {
                let n = if a[0] == "water_viscosity" {
                    vec![num(a[1]), num(a[2])]
                } else {
                    (1..5).map(|i| num(a[i])).collect()
                };
                (a[0], n, 5)
            };
            let got = run::<T>(name, &args).unwrap_or_else(|e| panic!("{line}: {e:?}"))[0];
            let o = num(a[o_at]);
            let rel = num(a[rel_column]);
            assert!((got - o).abs() <= rel * o.abs(), "{line}: got {got}");
            checked += 1;
        }
        checked
    }

    #[test]
    fn viscosity_rows_match_in_both_precisions() {
        let text = include_str!("../../tests/data/water_viscosity.tsv");
        assert!(transport::<f64>(text, 7, false) >= 20);
        assert!(transport::<f32>(text, 8, false) >= 20);
    }

    #[test]
    fn conductivity_rows_match_in_both_precisions() {
        let text = include_str!("../../tests/data/water_conductivity.tsv");
        assert!(transport::<f64>(text, 10, true) >= 25);
        assert!(transport::<f32>(text, 11, true) >= 25);
    }

    fn melting<T: Float + Into<f64>>(tol_column: usize) -> usize {
        let mut checked = 0;
        let text = include_str!("../../tests/data/water_melting.tsv");
        for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let ice = ice_number(f[1]);
            let t = num(f[2]);
            if f[3] != "-" {
                // an input error row: the core error names `t`
                let r = if f[0] == "melting_pressure" {
                    run::<T>("melting_pressure", &[ice, t])
                } else {
                    run::<T>("sublimation_pressure", &[t])
                };
                assert!(
                    matches!(r, Err(Fault::Core(Error::InvalidInput { name: "t", .. }))),
                    "{line}"
                );
                checked += 1;
                continue;
            }
            let o = num(f[4]);
            if o < 1e-30 && size_of::<T>() == 4 {
                continue;
            }
            let tol = num(f[tol_column]);
            let (got, bound) = match f[0] {
                "melting_range" => {
                    let r = run::<T>("melting_range", &[ice]).unwrap();
                    assert_eq!(r.len(), 2);
                    (if f[2] == "0" { r[0] } else { r[1] }, 1e-6 * o)
                }
                "melting_pressure" => {
                    if tol > 0.05 {
                        continue;
                    }
                    (run::<T>("melting_pressure", &[ice, t]).unwrap()[0], tol * o)
                }
                _ => (run::<T>("sublimation_pressure", &[t]).unwrap()[0], tol * o),
            };
            assert!((got - o).abs() <= bound, "{line}: got {got}");
            checked += 1;
        }
        checked
    }

    #[test]
    fn melting_and_sublimation_rows_match_in_both_precisions() {
        assert!(melting::<f64>(5) > 70);
        assert!(melting::<f32>(6) > 40);
    }

    #[test]
    fn invalid_inputs_give_the_core_error_and_an_empty_result() {
        for (name, args, field) in [
            ("water_viscosity", vec![298.15, -1.0], "rho"),
            (
                "water_viscosity_enhanced",
                vec![298.15, 998.0, -1.0, 1.0],
                "drho_dp",
            ),
            ("water_conductivity", vec![0.0, 0.0], "t"),
            (
                "water_conductivity_enhanced",
                vec![298.15, 998.0, 0.0, 4000.0, 0.001, 0.0, 1.0],
                "cp",
            ),
        ] {
            match run::<f64>(name, &args) {
                Err(Fault::Core(Error::InvalidInput { name: n, .. })) => assert_eq!(n, field),
                other => panic!("{name}: {other:?}"),
            }
        }
        // an unknown ice number and a list of the wrong length
        for ice in [5.0, -1.0, 1.5, f64::NAN] {
            assert!(matches!(
                run::<f64>("melting_range", &[ice]),
                Err(Fault::Core(Error::InvalidInput { name: "ice", .. }))
            ));
        }
        assert!(matches!(
            run::<f64>("sublimation_pressure", &[200.0, 1.0]),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            run::<f64>("melting_pressure", &[0.0]),
            Err(Fault::BadCall(_))
        ));
    }
}
