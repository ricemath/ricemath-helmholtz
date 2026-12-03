//! Exact boundary cases for density and dilute-gas root solvers.
use ricemath_helmholtz::virial::{boyle_temperature, joule_thomson_inversion_zero_density};
use ricemath_helmholtz::{Error, Fluid, Ideal, Phase, PowerTerm, Residual, density_pt};

fn fluid(power: &[PowerTerm<f64>]) -> Fluid<'_, f64> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 1.0,
        p_crit: 1.0,
        rho_crit: 1.0,
        rho_max: 4.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.0,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power,
            gauss: &[],
            nonanalytic: &[],
        },
    }
}

#[test]
fn density_includes_the_upper_limit() {
    // Given an ideal gas, when p = rho_max R T, then every phase includes rho_max.
    let f = fluid(&[]);
    for phase in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
        assert_eq!(
            density_pt(&f, 4.0, 1.0, phase).unwrap().to_bits(),
            4.0_f64.to_bits()
        );
    }
}

#[test]
fn distinct_roots_choose_the_lower_gibbs_energy() {
    // p = rho (rho - 1) (rho - 2) / 2; at p = 21/128 the vapor is 1/4.
    // The liquid has lower Gibbs energy (the difference exceeds 0.1 RT).
    let power = [
        PowerTerm {
            n: -1.5,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 0.25,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
    ];
    let f = fluid(&power);
    let liquid = density_pt(&f, 21.0 / 128.0, 1.0, Phase::Liquid).unwrap();
    let vapor = density_pt(&f, 21.0 / 128.0, 1.0, Phase::Vapor).unwrap();
    assert!((vapor - 0.25).abs() <= 4.0 * f64::EPSILON);
    assert!(liquid > 2.0);
    assert_eq!(
        density_pt(&f, 21.0 / 128.0, 1.0, Phase::Stable)
            .unwrap()
            .to_bits(),
        liquid.to_bits()
    );
}

#[test]
fn inversion_rejects_equal_and_nonfinite_upper_limits() {
    let f = fluid(&[]);
    for hi in [1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            joule_thomson_inversion_zero_density(&f, 1.0, hi),
            Err(Error::InvalidInput { name: "t_hi", .. })
        ));
    }
}

#[test]
fn a_unique_repulsive_root_uses_the_vapor_bits_for_stable() {
    // Positive linear residuals give a strictly increasing pressure: only one root exists.
    for n in [0.125, 0.5, 1.0, 2.0, 8.0, 32.0] {
        let power = [PowerTerm {
            n,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        }];
        let mut f = fluid(&power);
        f.rho_max = 128.0;
        for p in [0.125, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 8.0, 16.0] {
            let vapor = density_pt(&f, p, 1.0, Phase::Vapor).unwrap();
            assert_eq!(
                density_pt(&f, p, 1.0, Phase::Stable).unwrap().to_bits(),
                vapor.to_bits(),
                "n={n}, p={p}"
            );
        }
    }
}

#[test]
fn roots_at_exact_endpoints_and_midpoints() {
    // B = 1 - 1/T: Boyle root 1; the inversion numerator has root 2.
    let power = [
        PowerTerm {
            n: 1.0,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: -1.0,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
    ];
    let f = fluid(&power);
    for (lo, hi) in [(1.0, 4.0), (0.5, 1.0), (0.5, 1.5), (0.125, 8.0)] {
        assert_eq!(
            boyle_temperature(&f, lo, hi).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            joule_thomson_inversion_zero_density(&f, 2.0 * lo, 2.0 * hi)
                .unwrap()
                .to_bits(),
            2.0_f64.to_bits()
        );
    }
}
