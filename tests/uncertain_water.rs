//! Uncertain forms of the melting, sublimation, viscosity and conductivity functions.
//! The oracle values are `tests/data/uncertain_reference.tsv` (replayed by `tests/uncertain.rs`);
//! these tests check the bits, the gradient against a central difference, the warnings, the
//! corners (S1, S2, S3) and a fixed-seed Monte Carlo run with linked inputs.

use ricemath_helmholtz::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_helmholtz::water_conductivity::{
    WaterConductivityCritical, WaterConductivityCriticalU, water_conductivity,
    water_conductivity_enhanced, water_conductivity_enhanced_propagate,
    water_conductivity_enhanced_u, water_conductivity_propagate, water_conductivity_u,
    water_conductivity_u_f32,
};
use ricemath_helmholtz::water_melting::{
    IceForm, melting_pressure, melting_pressure_propagate, melting_pressure_u,
    sublimation_pressure, sublimation_pressure_propagate, sublimation_pressure_u,
};
use ricemath_helmholtz::water_viscosity::{
    water_viscosity, water_viscosity_enhanced, water_viscosity_enhanced_propagate,
    water_viscosity_enhanced_u, water_viscosity_propagate, water_viscosity_u,
};

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

const ICE: [(IceForm, f64); 5] = [
    (IceForm::Ih, 260.0),
    (IceForm::III, 254.0),
    (IceForm::V, 265.0),
    (IceForm::VI, 300.0),
    (IceForm::VII, 400.0),
];

#[test]
fn melting_and_sublimation_bits_gradient_and_exact() {
    for (ice, t) in ICE {
        let r = melting_pressure_u(ice, m(t, 0.01)).unwrap();
        let plain = melting_pressure(ice, t).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        let exact = melting_pressure_u(ice, m(t, 0.0)).unwrap();
        assert_eq!(exact.std_dev, 0.0);
        let p = melting_pressure_propagate(ice, [t], [0.01], None).unwrap();
        let h = 1e-4;
        let fd = (melting_pressure(ice, t + h).unwrap() - melting_pressure(ice, t - h).unwrap())
            / (2.0 * h);
        assert!(
            rel(p.gradient[0], fd) < 1e-6,
            "{ice:?} {} {fd}",
            p.gradient[0]
        );
        assert!(rel(r.std_dev, fd.abs() * 0.01) < 1e-6);
    }
    let r = sublimation_pressure_u(m(230.0, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        sublimation_pressure(230.0_f64).unwrap().to_bits()
    );
    let p = sublimation_pressure_propagate([230.0], [0.1], None).unwrap();
    let fd =
        (sublimation_pressure(230.001).unwrap() - sublimation_pressure(229.999).unwrap()) / 0.002;
    assert!(rel(p.gradient[0], fd) < 1e-6);
    assert_eq!(sublimation_pressure_u(m(230.0, 0.0)).unwrap().std_dev, 0.0);
}

#[test]
fn viscosity_and_conductivity_bits_gradient_and_exact() {
    let (t, rho) = (400.0, 900.0);
    let r = water_viscosity_u(m(t, 0.5), m(rho, 2.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        water_viscosity(t, rho).unwrap().to_bits()
    );
    let p = water_viscosity_propagate([t, rho], [0.5, 2.0], None).unwrap();
    let f = |a: f64, b: f64| water_viscosity(a, b).unwrap();
    assert!(rel(p.gradient[0], (f(t + 1e-4, rho) - f(t - 1e-4, rho)) / 2e-4) < 1e-6);
    assert!(rel(p.gradient[1], (f(t, rho + 1e-4) - f(t, rho - 1e-4)) / 2e-4) < 1e-6);
    assert_eq!(
        water_viscosity_u(m(t, 0.0), m(rho, 0.0)).unwrap().std_dev,
        0.0
    );

    let r = water_conductivity_u(m(t, 0.5), m(rho, 2.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        water_conductivity(t, rho).unwrap().to_bits()
    );
    let p = water_conductivity_propagate([t, rho], [0.5, 2.0], None).unwrap();
    let f = |a: f64, b: f64| water_conductivity(a, b).unwrap();
    assert!(rel(p.gradient[0], (f(t + 1e-4, rho) - f(t - 1e-4, rho)) / 2e-4) < 1e-6);
    assert!(rel(p.gradient[1], (f(t, rho + 1e-4) - f(t, rho - 1e-4)) / 2e-4) < 1e-6);
    let r32 = water_conductivity_u_f32(
        Measured::new(400.0_f32, 0.5).unwrap(),
        Measured::new(900.0_f32, 2.0).unwrap(),
    )
    .unwrap();
    assert_eq!(
        r32.value.to_bits(),
        water_conductivity(400.0_f32, 900.0).unwrap().to_bits()
    );
}

/// A state with a measurable enhancement: chi = 0.146.
const ENH: [f64; 7] = [400.0, 900.0, 4200.0, 3800.0, 2.5e-4, 1.0e-6, 1.0e-7];

fn crit_u(x: [f64; 7], u: [f64; 7]) -> WaterConductivityCriticalU<f64> {
    WaterConductivityCriticalU::new_u(
        m(x[2], u[2]),
        m(x[3], u[3]),
        m(x[4], u[4]),
        m(x[5], u[5]),
        m(x[6], u[6]),
    )
}

fn crit(x: [f64; 7]) -> WaterConductivityCritical<f64> {
    WaterConductivityCritical {
        cp: x[2],
        cv: x[3],
        viscosity: x[4],
        drho_dp: x[5],
        drho_dp_ref: x[6],
    }
}

#[test]
fn enhanced_bits_gradient_and_exact() {
    let x = ENH;
    let u = [0.5, 2.0, 10.0, 10.0, 1e-6, 1e-8, 1e-9];
    let r = water_viscosity_enhanced_u(m(x[0], u[0]), m(x[1], u[1]), m(x[5], u[5]), m(x[6], u[6]))
        .unwrap();
    let plain = water_viscosity_enhanced(x[0], x[1], x[5], x[6]).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let p = water_viscosity_enhanced_propagate(
        [x[0], x[1], x[5], x[6]],
        [u[0], u[1], u[5], u[6]],
        None,
    )
    .unwrap();
    let base = [x[0], x[1], x[5], x[6]];
    for i in 0..4 {
        let h = base[i] * 1e-4;
        let (mut a, mut b) = (base, base);
        a[i] += h;
        b[i] -= h;
        let fd = (water_viscosity_enhanced(a[0], a[1], a[2], a[3]).unwrap()
            - water_viscosity_enhanced(b[0], b[1], b[2], b[3]).unwrap())
            / (2.0 * h);
        assert!(
            rel(p.gradient[i], fd) < 1e-5,
            "viscosity input {i}: {} {fd}",
            p.gradient[i]
        );
    }
    let zero =
        water_viscosity_enhanced_u(m(x[0], 0.0), m(x[1], 0.0), m(x[5], 0.0), m(x[6], 0.0)).unwrap();
    assert_eq!(zero.std_dev, 0.0);

    let c = crit_u(x, u);
    let r = water_conductivity_enhanced_u(m(x[0], u[0]), m(x[1], u[1]), &c).unwrap();
    let plain = water_conductivity_enhanced(x[0], x[1], &crit(x)).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let p = water_conductivity_enhanced_propagate(x, u, None).unwrap();
    for i in 0..7 {
        let h = x[i] * 1e-4;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let fd = (water_conductivity_enhanced(a[0], a[1], &crit(a)).unwrap()
            - water_conductivity_enhanced(b[0], b[1], &crit(b)).unwrap())
            / (2.0 * h);
        assert!(
            rel(p.gradient[i], fd) < 1e-5,
            "conductivity input {i}: {} {fd}",
            p.gradient[i]
        );
    }
    let zero =
        water_conductivity_enhanced_u(m(x[0], 0.0), m(x[1], 0.0), &crit_u(x, [0.0; 7])).unwrap();
    assert_eq!(zero.std_dev, 0.0);
}

#[test]
fn near_limit_warnings_name_the_input() {
    let r = melting_pressure_u(IceForm::Ih, m(251.2, 0.5)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "t"));
    let r = sublimation_pressure_u(m(273.0, 0.5)).unwrap();
    assert_eq!(r.warning.unwrap().input, "t");
    let r = water_viscosity_u(m(400.0, 0.5), m(1.0, 2.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "rho");
    let r = water_conductivity_u(m(400.0, 0.5), m(1.0, 2.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "rho");
    assert!(
        water_viscosity_u(m(400.0, 0.5), m(900.0, 2.0))
            .unwrap()
            .warning
            .is_none()
    );
    // a nominal value outside the range is an error, as in the plain call
    assert!(matches!(
        melting_pressure_u(IceForm::Ih, m(200.0, 0.5)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(matches!(
        sublimation_pressure_propagate([230.0], [-1.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    assert!(matches!(
        water_viscosity_propagate([400.0, 900.0], [0.5, 2.0], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let asym = [[1.0, 0.5], [0.4, 1.0]];
    assert!(water_conductivity_propagate([400.0, 900.0], [0.5, 2.0], Some(&asym)).is_err());
}

/// The density at which `chi` has a value, for `drho_dp_ref = 0`: the susceptibility
/// difference is `rho / 322 * (22.064e6 / 322) * drho_dp`.
fn dp_for_chi(chi: f64, rho: f64) -> f64 {
    chi / (rho / 322.0 * (22.064e6 / 322.0))
}

#[test]
fn viscosity_corner_s1_gives_warning_and_not_less_std_dev() {
    // xi = 0.3817016416 nm needs chi = 0.06 (xi / 0.13)^(1.239 / 0.630)
    let chi = 0.06 * (0.381_701_641_6_f64 / 0.13).powf(1.239 / 0.630);
    let rho = 900.0;
    let dp = dp_for_chi(chi, rho);
    let (t, u_dp) = (400.0, dp * 1e-3);
    let r = water_viscosity_enhanced_u(m(t, 0.0), m(rho, 0.0), m(dp, u_dp), m(0.0, 0.0)).unwrap();
    let w = r.warning.expect("corner S1 gives near_limit");
    assert_eq!(w.input, "drho_dp");
    let p =
        water_viscosity_enhanced_propagate([t, rho, dp, 0.0], [0.0, 0.0, u_dp, 0.0], None).unwrap();
    // the std_dev is at least the gradient result, and equal to u + s with s about 0
    assert!(rel(r.std_dev, p.gradient[2].abs() * u_dp) < 1e-9);
}

#[test]
fn conductivity_corner_s3_gives_warning() {
    // y = xi / 0.4 = 1.2e-7 at the change of the formula
    let xi = 1.2e-7_f64 * 0.40;
    let chi = 0.06 * (xi / 0.13).powf(1.239 / 0.630);
    let rho = 900.0;
    let mut x = ENH;
    x[5] = dp_for_chi(chi, rho);
    x[6] = 0.0;
    let mut u = [0.0; 7];
    u[5] = x[5] * 1e-2;
    // only the density slope is uncertain: the step of 1e-10 is larger than 1 % of the result
    // std_dev (about 5e-13), so this is a jump and the only output is an error
    assert!(matches!(
        water_conductivity_enhanced_u(m(x[0], 0.0), m(x[1], 0.0), &crit_u(x, u)),
        Err(UncertainError::Unavailable(_))
    ));
    // with a large uncertainty of the temperature the step is below 1 %: a corner
    let r = water_conductivity_enhanced_u(m(x[0], 50.0), m(x[1], 0.0), &crit_u(x, u)).unwrap();
    assert_eq!(r.warning.unwrap().input, "drho_dp");
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
}

#[test]
fn clamp_corner_s2_gives_warning() {
    // chi = 0 exactly: drho_dp = drho_dp_ref * 970.644 / t
    let (t, rho) = (400.0, 900.0);
    let rf = 1.0e-7;
    let dp = rf * 970.644 / t;
    let r =
        water_viscosity_enhanced_u(m(t, 0.0), m(rho, 0.0), m(dp, dp * 1e-3), m(rf, 0.0)).unwrap();
    assert!(r.warning.is_some());
    assert!(r.std_dev.is_finite());
}

/// A small fixed-seed generator and a normal variate (Box-Muller).
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

#[test]
fn monte_carlo_with_linked_inputs() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (t0, rho0, ut, urho, corr) = (400.0, 900.0, 1.0, 5.0, 0.9);
    let r = [[1.0, corr], [corr, 1.0]];
    let uv = water_viscosity_propagate([t0, rho0], [ut, urho], Some(&r)).unwrap();
    let uc = water_conductivity_propagate([t0, rho0], [ut, urho], Some(&r)).unwrap();
    let n = 20000;
    let (mut sv, mut sv2, mut sc, mut sc2) = (0.0, 0.0, 0.0, 0.0);
    for _ in 0..n {
        let (a, b) = (rng.normal(), rng.normal());
        let t = t0 + ut * a;
        let rho = rho0 + urho * (corr * a + (1.0 - corr * corr).sqrt() * b);
        let v = water_viscosity(t, rho).unwrap();
        let c = water_conductivity(t, rho).unwrap();
        sv += v;
        sv2 += v * v;
        sc += c;
        sc2 += c * c;
    }
    let nf = f64::from(n);
    let sd = |s: f64, s2: f64| ((s2 - s * s / nf) / (nf - 1.0)).sqrt();
    assert!(rel(sd(sv, sv2), uv.output.std_dev) < 0.03);
    assert!(rel(sd(sc, sc2), uc.output.std_dev) < 0.03);
    // linked inputs differ from independent inputs
    let ind = water_viscosity_propagate([t0, rho0], [ut, urho], None).unwrap();
    assert!(rel(ind.output.std_dev, uv.output.std_dev) > 0.01);
}

/// Given the rows `wat` of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits), when they
/// are replayed, then the derivative and the `std_dev` agree to a relative 1e-9.
#[test]
fn melting_reference_rows_replay() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("wat\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let (t, u, g, want) = (num(2), num(3), num(4), num(5));
        let (run, prop) = if f[1] == "sublimation_pressure" {
            (
                sublimation_pressure_u(m(t, u)),
                sublimation_pressure_propagate([t], [u], None),
            )
        } else {
            let ice = match f[1].trim_start_matches("melting_pressure_") {
                "Ih" => IceForm::Ih,
                "III" => IceForm::III,
                "V" => IceForm::V,
                "VI" => IceForm::VI,
                _ => IceForm::VII,
            };
            (
                melting_pressure_u(ice, m(t, u)),
                melting_pressure_propagate(ice, [t], [u], None),
            )
        };
        let (run, prop) = (run.unwrap(), prop.unwrap());
        assert!(rel(run.std_dev, want) < 1e-9, "{line}: {}", run.std_dev);
        assert!(
            rel(prop.gradient[0], g) < 1e-9,
            "{line}: {}",
            prop.gradient[0]
        );
        rows += 1;
    }
    assert_eq!(rows, 36);
}
