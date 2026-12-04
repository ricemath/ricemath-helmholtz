//! Boundary and scaling regressions for saturation and dilute-gas solvers.
use ricemath_helmholtz::saturation::{saturation_t, vaporization};
use ricemath_helmholtz::virial::{boyle_temperature, joule_thomson_inversion_zero_density};
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual};

fn fluid(power: &[PowerTerm<f64>]) -> Fluid<'_, f64> {
    Fluid {
        t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
        t_crit: 1.0, p_crit: 1.0, rho_crit: 1.0, rho_max: 4.0,
        ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
        residual: Residual { power, gauss: &[], nonanalytic: &[] },
    }
}

fn term(n: f64, d: u32, t: f64) -> PowerTerm<f64> {
    PowerTerm { n, d, t, l: 0, gamma: 0.0 }
}

#[test]
fn positive_lower_boyle_residual_keeps_the_bracket() {
    // Given B = 1/T - 1, when bisected from a positive residual, then T = 1.
    let power = [term(1.0, 1, 1.0), term(-1.0, 1, 0.0)];
    let f = fluid(&power);
    assert_eq!(boyle_temperature(&f, 0.25, 2.0).unwrap().to_bits(), 1.0_f64.to_bits());
}

#[test]
fn adjacent_temperature_endpoints_terminate_at_the_rounded_midpoint() {
    // Given a root bracket of adjacent floats, when the midpoint rounds to an
    // endpoint, then both solvers return that endpoint without losing the bracket.
    let power = [term(1.0, 1, 0.0), term(-1.0, 1, 1.0)];
    let f = fluid(&power);
    let lo = f64::from_bits(1.0_f64.to_bits() - 1);
    let hi = f64::from_bits(1.0_f64.to_bits() + 1);
    assert_eq!(boyle_temperature(&f, lo, hi).unwrap().to_bits(), 1.0_f64.to_bits());
    assert_eq!(joule_thomson_inversion_zero_density(&f, 2.0 * lo, 2.0 * hi).unwrap().to_bits(), 2.0_f64.to_bits());
}

#[test]
fn saturation_relative_steps_do_not_depend_on_density_units() {
    // Given the same polynomial EOS expressed in different density units,
    // when solving coexistence, then the Newton step count stays the same.
    let power = [term(-1.0, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let f = fluid(&power);
    let reference = saturation_t(&f, 0.9, 1.9, 0.3).unwrap();
    for scale in [0.000_976_562_5, 1024.0] {
        let mut scaled = f;
        scaled.rho_red = scale;
        let scaled_power = [term(-scale, 1, 1.0), term(scale * scale / 6.0, 2, 0.0)];
        scaled.residual.power = &scaled_power;
        let result = saturation_t(&scaled, 0.9, 1.9, 0.3).unwrap();
        assert_eq!(result.iterations, reference.iterations);
        assert!((result.rho_l - reference.rho_l).abs() <= 8.0 * f64::EPSILON * reference.rho_l);
        assert!((result.rho_v - reference.rho_v).abs() <= 8.0 * f64::EPSILON * reference.rho_v);
    }
}

#[test]
fn saturation_rejects_a_trivial_solution() {
    // Given nearby starts in a single phase, when the step tolerance is met,
    // then a trivial phase split is rejected rather than returned as saturation.
    let power = [term(-1.0, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let f = fluid(&power);
    let result = saturation_t(&f, 0.5, 0.1 * (1.0 + libm::ldexp(1.0, -25)), 0.1);
    assert!(matches!(result, Err(Error::NoConvergence {
        reason: "saturation iteration reached the trivial solution"
    })));
}

#[test]
fn saturation_output_overflow_is_not_a_success() {
    // Given a finite reduced coexistence solution, when dimensional pressure
    // overflows, then saturation and vaporization report a non-finite output.
    let power = [term(-1.0, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let mut f = fluid(&power);
    f.r = f64::MAX;
    f.rho_red = 16.0;
    for result in [saturation_t(&f, 0.9, 1.9 * 16.0, 0.3 * 16.0).map(|_| ()),
        vaporization(&f, 0.9, 1.9 * 16.0, 0.3 * 16.0).map(|_| ())] {
        assert!(matches!(result, Err(Error::NoValue { reason: "saturation output is not finite" })));
    }
}

#[test]
fn probe_vaporization() {
    let power = [term(-1.0, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    for t in [0.25, 0.3, 0.4, 0.5, 0.6] {
        for divisor in [4.0, 8.0, 16.0, 32.0] {
            for offset in [-32.0, -16.0, -8.0, 0.0, 8.0, 16.0, 32.0] {
                let mut f = fluid(&power);
                f.r = f64::MAX / divisor;
                f.rho_red = 0.001;
                f.rho_max = 1.0;
                f.rho_crit = 0.001;
                f.molar_mass = f64::MAX;
                f.ideal.a1 = offset;
                let result = vaporization(&f, t, 3.0 / t * f.rho_red, libm::exp(-1.5 / (t*t)) * f.rho_red);
                if matches!(result, Err(Error::NoValue { reason: "vaporization output is not finite" })) {
                    println!("vapor t={t} divisor={divisor} offset={offset}");
                }
            }
        }
    }
}
