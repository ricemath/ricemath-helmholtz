//! First-order uncertainty of scalar EOS outputs, checked against analytic models.
use num_core::measured::Measured;
use ricemath_helmholtz::density::{density_pt, density_pt_u};
use ricemath_helmholtz::saturation_p::{ancillary_temperature, ancillary_temperature_u};
use ricemath_helmholtz::virial::{
    joule_thomson_zero_density, joule_thomson_zero_density_u, virial_b, virial_b_u, virial_c,
    virial_c_u,
};
use ricemath_helmholtz::{Fluid, Ideal, Phase, PowerTerm, Residual};

fn fluid() -> Fluid<'static, f64> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 1.0,
        p_crit: 1.0,
        rho_crit: 1.0,
        rho_max: 100.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &[],
            gauss: &[],
            nonanalytic: &[],
        },
    }
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-15), "{a} {b}");
}

#[test]
fn given_ideal_gas_when_density_is_propagated_then_independent_slopes_and_bits_match() {
    let f = fluid();
    let p = Measured::new(0.3, 0.001).unwrap();
    let t = Measured::new(3.0, 0.01).unwrap();
    let y = density_pt_u(&f, p, t, Phase::Vapor).unwrap();
    assert_eq!(
        y.value.to_bits(),
        density_pt(&f, p.value(), t.value(), Phase::Vapor)
            .unwrap()
            .to_bits()
    );
    near(
        y.std_dev,
        (p.std_dev() / t.value()).hypot(p.value() * t.std_dev() / t.value().powi(2)),
    );
    assert_eq!(
        density_pt_u(&f, Measured::exact(0.3), Measured::exact(3.0), Phase::Vapor)
            .unwrap()
            .std_dev,
        0.0
    );
    assert!(density_pt_u(&f, Measured::exact(-1.0), t, Phase::Vapor).is_err());
}

#[test]
fn given_power_model_when_virials_are_propagated_then_analytic_slopes_and_bits_match() {
    let terms = [
        PowerTerm {
            n: 2.0,
            d: 1,
            t: 2.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 3.0,
            d: 2,
            t: 3.0,
            l: 0,
            gamma: 0.0,
        },
    ];
    let mut f = fluid();
    f.residual.power = &terms;
    let t = Measured::new(4.0, 0.01).unwrap();
    let b = virial_b_u(&f, t).unwrap();
    let c = virial_c_u(&f, t).unwrap();
    let j = joule_thomson_zero_density_u(&f, t).unwrap();
    assert_eq!(
        b.value.to_bits(),
        virial_b(&f, t.value()).unwrap().to_bits()
    );
    assert_eq!(
        c.value.to_bits(),
        virial_c(&f, t.value()).unwrap().to_bits()
    );
    assert_eq!(
        j.value.to_bits(),
        joule_thomson_zero_density(&f, t.value()).unwrap().to_bits()
    );
    near(b.std_dev, 4.0 / 4.0_f64.powi(3) * 0.01);
    near(c.std_dev, 18.0 / 4.0_f64.powi(4) * 0.01);
    near(j.std_dev, 12.0 / (2.5 * 4.0_f64.powi(3)) * 0.01);
    assert_eq!(virial_c_u(&f, Measured::exact(4.0)).unwrap().std_dev, 0.0);
    assert!(virial_b_u(&f, Measured::exact(0.0)).is_err());
}

#[test]
fn given_exponential_fit_when_inverted_then_implicit_slopes_and_bits_match() {
    use ricemath_helmholtz::AncillaryTerm;
    // n=-1, exponent=1 gives T=Tc/(1-ln(p/pc)).
    let terms = [AncillaryTerm { n: -1.0, t: 1.0 }];
    let tc = Measured::new(10.0, 0.01).unwrap();
    let pc = Measured::new(2.0, 0.002).unwrap();
    let p = Measured::new(1.0, 0.001).unwrap();
    let y = ancillary_temperature_u(&terms, tc, pc, 1.0, p).unwrap();
    assert_eq!(
        y.value.to_bits(),
        ancillary_temperature(&terms, 10.0, 2.0, 1.0, 1.0)
            .unwrap()
            .to_bits()
    );
    let d = 1.0 - (p.value() / pc.value()).ln();
    near(
        y.std_dev,
        (tc.std_dev() / d)
            .hypot(tc.value() * pc.std_dev() / (d * d * pc.value()))
            .hypot(tc.value() * p.std_dev() / (d * d * p.value())),
    );
}

#[test]
fn given_exact_or_outside_inputs_when_called_then_zero_spread_warnings_and_errors_are_explicit() {
    let f = fluid();
    let t = Measured::exact(3.0);
    for result in [
        virial_b_u(&f, t),
        virial_c_u(&f, t),
        joule_thomson_zero_density_u(&f, t),
    ] {
        let result = result.unwrap();
        assert_eq!(result.std_dev, 0.0);
        assert!(result.warning.is_none());
    }
    let bad = Measured::exact(-1.0);
    assert!(virial_c_u(&f, bad).is_err());
    assert!(joule_thomson_zero_density_u(&f, bad).is_err());
    let near_edge = density_pt_u(&f, Measured::new(0.3, 0.2).unwrap(), t, Phase::Vapor).unwrap();
    assert_eq!(near_edge.warning.unwrap().input, "p");
    let terms = [ricemath_helmholtz::AncillaryTerm { n: -1.0, t: 1.0 }];
    let y = ancillary_temperature_u(
        &terms,
        Measured::exact(10.0),
        Measured::exact(2.0),
        1.0,
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(y.std_dev, 0.0);
    assert!(y.warning.is_none());
    assert!(
        ancillary_temperature_u(
            &terms,
            Measured::exact(10.0),
            Measured::exact(2.0),
            1.0,
            bad
        )
        .is_err()
    );
}
