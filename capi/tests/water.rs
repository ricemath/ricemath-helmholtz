//! Given independent water references, C calls preserve their tolerances and errors.
use core::ptr;
use ricemath_helmholtz_capi::*;

macro_rules! replay {
    ($test:ident, $t:ty, $mu:ident, $mue:ident, $lambda:ident, $lambdae:ident,
     $critical:ident, $melt:ident, $range:ident, $range_type:ident, $sub:ident, $single:expr) => {
        #[test]
        fn $test() {
            let single = $single;
            let n = |s: &str| s.parse::<$t>().unwrap();
            let mut checked = 0;
            for (text, conductivity) in [
                (include_str!("../../tests/data/water_viscosity.tsv"), false),
                (
                    include_str!("../../tests/data/water_conductivity.tsv"),
                    true,
                ),
            ] {
                for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
                    let a: Vec<_> = line.split('\t').collect();
                    let mut out: $t = -1.0;
                    let enhanced = a[0].ends_with("_enhanced");
                    // SAFETY: local inputs and output are valid and disjoint; null detail is allowed.
                    let code = unsafe {
                        if conductivity {
                            if enhanced {
                                let c = $critical {
                                    cp: n(a[3]),
                                    cv: n(a[4]),
                                    viscosity: n(a[5]),
                                    drho_dp: n(a[6]),
                                    drho_dp_ref: n(a[7]),
                                };
                                $lambdae(n(a[1]), n(a[2]), &c, &mut out, ptr::null_mut())
                            } else {
                                $lambda(n(a[1]), n(a[2]), &mut out, ptr::null_mut())
                            }
                        } else if enhanced {
                            $mue(
                                n(a[1]),
                                n(a[2]),
                                n(a[3]),
                                n(a[4]),
                                &mut out,
                                ptr::null_mut(),
                            )
                        } else {
                            $mu(n(a[1]), n(a[2]), &mut out, ptr::null_mut())
                        }
                    };
                    assert_eq!(code, 0, "{line}");
                    let ocol = if conductivity { 8 } else { 5 };
                    let rel = a[ocol + if single { 3 } else { 2 }].parse::<f64>().unwrap();
                    for col in [ocol, ocol + 1] {
                        let reference = a[col].parse::<f64>().unwrap();
                        assert!(
                            (f64::from(out) - reference).abs() <= rel * reference.abs(),
                            "{line}: {out}"
                        );
                    }
                    checked += 1;
                }
            }
            assert!(checked > 10);
        }
    };
}
macro_rules! replay_melting {
    ($test:ident, $t:ty, $melt:ident, $range:ident, $range_type:ident, $sub:ident, $single:expr) => {
        #[test]
        fn $test() {
            let single = $single;
            let n = |s: &str| s.parse::<$t>().unwrap();
            let mut checked = 0;
            for line in include_str!("../../tests/data/water_melting.tsv")
                .lines()
                .filter(|s| !s.starts_with('#'))
                .skip(1)
            {
                let a: Vec<_> = line.split('\t').collect();
                let ice = match a[1] {
                    "Ih" => 0,
                    "III" => 1,
                    "V" => 2,
                    "VI" => 3,
                    _ => 4,
                };
                let expected_error = a[3] != "-";
                let o = if expected_error {
                    0.0
                } else {
                    a[4].parse::<f64>().unwrap()
                };
                let rel = a[if single { 6 } else { 5 }].parse::<f64>().unwrap_or(0.0);
                if !expected_error && single && (o < 1e-30 || rel > 0.05) {
                    continue;
                }
                let mut out: $t = -1.0;
                // SAFETY: local output storage is aligned, writable and disjoint.
                let code = unsafe {
                    match a[0] {
                        "melting_range" => {
                            let mut r = $range_type { lo: 0.0, hi: 0.0 };
                            let code = $range(ice, &mut r, ptr::null_mut());
                            out = if a[2] == "0" { r.lo } else { r.hi };
                            code
                        }
                        "melting_pressure" => $melt(ice, n(a[2]), &mut out, ptr::null_mut()),
                        _ => $sub(n(a[2]), &mut out, ptr::null_mut()),
                    }
                };
                if expected_error {
                    assert_eq!(code % 256, 1, "{line}");
                    assert_eq!(out, -1.0);
                } else {
                    assert_eq!(code, 0, "{line}");
                    let rel = if a[0] == "melting_range" { 1e-6 } else { rel };
                    assert!((f64::from(out) - o).abs() <= rel * o.abs(), "{line}: {out}");
                }
                checked += 1;
            }
            assert!(checked > 40);
        }
    };
}
replay!(
    reference_f64,
    f64,
    rm_helmholtz_water_viscosity,
    rm_helmholtz_water_viscosity_enhanced,
    rm_helmholtz_water_conductivity,
    rm_helmholtz_water_conductivity_enhanced,
    RmHelmholtzWaterConductivityCritical,
    rm_helmholtz_melting_pressure,
    rm_helmholtz_melting_range,
    RmHelmholtzMeltingRangeValues,
    rm_helmholtz_sublimation_pressure,
    false
);
replay!(
    reference_f32,
    f32,
    rm_helmholtz_water_viscosity_f32,
    rm_helmholtz_water_viscosity_enhanced_f32,
    rm_helmholtz_water_conductivity_f32,
    rm_helmholtz_water_conductivity_enhanced_f32,
    RmHelmholtzWaterConductivityCritical,
    rm_helmholtz_melting_pressure_f32,
    rm_helmholtz_melting_range_f32,
    RmHelmholtzMeltingRangeValues,
    rm_helmholtz_sublimation_pressure_f32,
    true
);

replay_melting!(
    melting_f64,
    f64,
    rm_helmholtz_melting_pressure,
    rm_helmholtz_melting_range,
    RmHelmholtzMeltingRangeValues,
    rm_helmholtz_sublimation_pressure,
    false
);
replay_melting!(
    melting_f32,
    f32,
    rm_helmholtz_melting_pressure_f32,
    rm_helmholtz_melting_range_f32,
    RmHelmholtzMeltingRangeValues,
    rm_helmholtz_sublimation_pressure_f32,
    true
);
