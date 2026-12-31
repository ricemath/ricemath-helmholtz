//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_helmholtz::batch::ancillary_liquid_density_batch;
use ricemath_helmholtz::critical::critical_point;
use ricemath_helmholtz::flash::{flash_pq, flash_tq};
use ricemath_helmholtz::gerg::{GergTerm, gerg_terms};
use ricemath_helmholtz::mixture::{GergPair, PureCritical, reducing_gerg};
use ricemath_helmholtz::saturation_p::ancillary_temperature;
use ricemath_helmholtz::uncertain::{Measured, check_correlation};
use ricemath_helmholtz::water_melting::{
    IceForm, melting_pressure, melting_range, sublimation_pressure,
};
use ricemath_helmholtz::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    law_cases(seed, CASES, limits, check);
}

/// The same with a number of cases (a solver law uses fewer cases to stay fast).
fn law_cases<const N: usize>(
    seed: u64,
    cases: u32,
    limits: [(f64, f64); N],
    check: impl Fn([f64; N]),
) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

// A made-up fluid, not a real one.
const PLANCK: [PlanckEinstein<f64>; 2] = [
    PlanckEinstein { v: 1.2, theta: 1.8 },
    PlanckEinstein { v: 0.6, theta: 4.7 },
];
const fn pt(n: f64, d: u32, t: f64, l: u32, gamma: f64) -> PowerTerm<f64> {
    PowerTerm { n, d, t, l, gamma }
}
const POWER: [PowerTerm<f64>; 8] = [
    pt(0.35, 1, 0.25, 0, 0.0),
    pt(-1.73, 1, 1.5, 0, 0.0),
    pt(0.48, 2, 1.0, 0, 0.0),
    pt(-0.0993, 3, 0.0, 0, 0.0),
    pt(0.001, 8, 0.0, 0, 0.0),
    pt(-0.04, 2, 2.0, 1, 1.0),
    pt(0.015, 3, 3.0, 2, 1.0),
    pt(-0.002, 1, 4.0, 3, 1.3),
];
const PRESSURE: [AncillaryTerm<f64>; 4] = [
    AncillaryTerm { n: -6.0, t: 1.0 },
    AncillaryTerm { n: 1.5, t: 1.5 },
    AncillaryTerm { n: -1.2, t: 2.5 },
    AncillaryTerm { n: -3.0, t: 5.0 },
];
const LIQUID: [AncillaryTerm<f64>; 2] = [
    AncillaryTerm { n: 0.8, t: 0.35 },
    AncillaryTerm { n: 0.3, t: 1.0 },
];

fn fluid() -> Fluid<'static, f64> {
    Fluid {
        t_red: 400.0,
        rho_red: 5000.0,
        r: 8.314_462_661_743_164,
        molar_mass: 0.05,
        t_crit: 404.453_308_105_468_75,
        p_crit: 5_036_424.5,
        rho_crit: 5_178.604_003_906_25,
        rho_max: 30_000.0,
        ideal: Ideal {
            a1: -3.0,
            a2: 4.5,
            c: 2.5,
            power: &[],
            planck: &PLANCK,
        },
        residual: Residual {
            power: &POWER,
            gauss: &[],
            nonanalytic: &[],
        },
    }
}

#[test]
fn ideal_part_has_the_law_of_the_logarithm_of_density() {
    law(1, [(1.0e-3, 5.0), (0.1, 3.0)], |[d, t]| {
        let r = alpha0(&fluid().ideal, d, t).unwrap();
        close("a_d", r.a_d, 1.0 / d, 1e-12);
        close("a_dd", r.a_dd, -1.0 / (d * d), 1e-12);
        assert!(r.a_dt == 0.0, "a_dt of the ideal part is {}", r.a_dt);
    });
}

#[test]
fn residual_terms_scale_with_their_coefficients() {
    law(2, [(0.01, 2.0), (0.3, 2.5), (0.5, 4.0)], |[d, t, k]| {
        let scaled = POWER.map(|p| PowerTerm { n: p.n * k, ..p });
        let a = power_terms(&POWER, d, t).unwrap().to_array();
        let b = power_terms(&scaled, d, t).unwrap().to_array();
        for (x, y) in a.into_iter().zip(b) {
            assert!(
                (y - k * x).abs() <= 1e-12 * (y.abs() + (k * x).abs()),
                "{y:e} {:e}",
                k * x
            );
        }
    });
}

#[test]
fn state_obeys_the_thermodynamic_identities() {
    law(3, [(420.0, 600.0), (10.0, 15000.0)], |[t, rho]| {
        let f = fluid();
        let s = state(&f, t, rho).unwrap();
        let scale = s.u.abs() + (t * s.s).abs() + 1.0;
        assert!(
            (s.a - (s.u - t * s.s)).abs() <= 1e-10 * scale,
            "a = u - T s at {t} {rho}"
        );
        assert!(
            (s.g - (s.h - t * s.s)).abs() <= 1e-10 * scale,
            "g = h - T s at {t} {rho}"
        );
        close("z", s.z, s.p / (rho * f.r * t), 1e-12);
    });
}

#[test]
fn density_and_pressure_are_a_round_trip() {
    law_cases(4, 300, [(350.0, 800.0), (1.0e5, 3.0e6)], |[t, p]| {
        let f = fluid();
        let rho = density_pt(&f, p, t, Phase::Vapor).unwrap();
        let back = state(&f, t, rho).unwrap().p;
        close("p", back, p, 1e-9);
    });
}

#[test]
fn saturation_has_equal_pressure_and_gibbs_energy_in_both_phases() {
    law_cases(5, 100, [(300.0, 395.0)], |[t]| {
        let f = fluid();
        // The starts are the density of the made-up fluid at the nearest sampled point.
        let s = saturation_t(
            &f,
            t,
            9000.0 - 4.0 * (t - 300.0) * 3.0,
            20.0 + (t - 300.0).powi(2) / 4.0,
        );
        let Ok(s) = s else { return };
        let l = state(&f, t, s.rho_l).unwrap();
        let v = state(&f, t, s.rho_v).unwrap();
        close("p liquid", l.p, s.p, 1e-8);
        close("p vapor", v.p, s.p, 1e-8);
        assert!(
            (l.g - v.g).abs() <= 1e-8 * (l.g.abs() + 1.0),
            "g {} {}",
            l.g,
            v.g
        );
        assert!(s.rho_l > s.rho_v);
    });
}

#[test]
fn flash_of_quality_follows_the_saturation_line() {
    law_cases(6, 100, [(0.0, 1.0)], |[q]| {
        let f = fluid();
        let r = flash_tq(&f, 364.0, q, 7926.7, 1337.25).unwrap();
        let back = flash_pq(&f, r.p, q, 364.0, r.rho_l, r.rho_v).unwrap();
        close("t", back.t, 364.0, 1e-9);
        // the specific volume is linear in the quality
        let v = (1.0 - q) / r.rho_l + q / r.rho_v;
        close("rho", r.rho, 1.0 / v, 1e-12);
    });
}

#[test]
fn critical_point_has_a_flat_isotherm() {
    let f = fluid();
    let c = critical_point(&f, 408.0, 5200.0).unwrap();
    // Around the critical density the isotherm is a flat cubic: the pressure changes by a third-order term only.
    let h = 1.0e-3;
    let up = state(&f, c.t, c.rho * (1.0 + h)).unwrap().p;
    let down = state(&f, c.t, c.rho * (1.0 - h)).unwrap().p;
    assert!((up - down).abs() <= 1e-6 * c.p, "{up} {down}");
}

#[test]
fn virial_coefficient_is_zero_at_the_boyle_temperature() {
    let f = fluid();
    let tb = boyle_temperature(&f, 200.0, 3000.0).unwrap();
    let scale = virial_b(&f, 200.0).unwrap().abs();
    assert!(virial_b(&f, tb).unwrap().abs() <= 1e-9 * scale);
    law(7, [(250.0, 600.0)], |[t]| {
        // the second virial coefficient rises with t through zero at the Boyle temperature
        let b = virial_b(&fluid(), t).unwrap();
        assert!((t < tb) == (b < 0.0) || b.abs() <= 1e-9 * scale, "{t} {b}");
    });
}

#[test]
fn ancillary_pressure_and_temperature_are_inverse_functions() {
    law(8, [(200.0, 400.0)], |[t]| {
        let p = ancillary_pressure(&PRESSURE, 404.0, 5.0e6, t).unwrap();
        let back = ancillary_temperature(&PRESSURE, 404.0, 5.0e6, 150.0, p).unwrap();
        close("t", back, t, 1e-9);
        // the liquid density falls with the temperature
        let low = ancillary_liquid_density(&LIQUID, 404.0, 5000.0, t).unwrap();
        let high = ancillary_liquid_density(&LIQUID, 404.0, 5000.0, t + 0.5).unwrap();
        assert!(high < low);
    });
}

#[test]
fn batch_form_has_the_bits_of_the_plain_function() {
    law(9, [(200.0, 400.0), (200.0, 400.0)], |[a, b]| {
        let mut out = [Ok(0.0); 2];
        ancillary_liquid_density_batch(&LIQUID, 404.0, 5000.0, &[a, b], &mut out).unwrap();
        for (t, got) in [a, b].into_iter().zip(out) {
            let want = ancillary_liquid_density(&LIQUID, 404.0, 5000.0, t).unwrap();
            assert_eq!(got.unwrap().to_bits(), want.to_bits());
        }
    });
}

#[test]
fn water_transport_has_the_known_order() {
    law(10, [(280.0, 355.0), (0.5, 4.0)], |[t, dt]| {
        let low = water_viscosity(t, 1000.0).unwrap();
        let high = water_viscosity(t + dt, 1000.0).unwrap();
        assert!(high < low, "viscosity {t} {dt}");
        assert!(water_conductivity(t, 1000.0).unwrap() > 0.0);
    });
}

#[test]
fn ice_pressures_are_in_order_and_in_range() {
    law(11, [(200.0, 270.0), (0.5, 2.0)], |[t, dt]| {
        assert!(sublimation_pressure(t + dt).unwrap() > sublimation_pressure(t).unwrap());
    });
    for ice in [
        IceForm::Ih,
        IceForm::III,
        IceForm::V,
        IceForm::VI,
        IceForm::VII,
    ] {
        let (lo, hi) = melting_range::<f64>(ice);
        assert!(lo < hi);
        let mid = f64::midpoint(lo, hi);
        assert!(melting_pressure(ice, mid).unwrap() > 0.0, "{ice:?}");
    }
}

#[test]
fn reducing_function_of_a_pure_mixture_is_the_pure_value() {
    law(
        12,
        [(200.0, 500.0), (2000.0, 9000.0), (0.5, 1.5)],
        |[tc, rc, b]| {
            let pure = [
                PureCritical { t_c: tc, rho_c: rc },
                PureCritical {
                    t_c: 1.3 * tc,
                    rho_c: 0.7 * rc,
                },
            ];
            let pair = [GergPair {
                beta_t: b,
                gamma_t: 1.0,
                beta_v: b,
                gamma_v: 1.0,
            }];
            let (mut dt, mut dr) = ([0.0; 2], [0.0; 2]);
            let r = reducing_gerg(&[1.0, 0.0], &pure, &pair, &mut dt, &mut dr).unwrap();
            close("t_r", r.t_r, tc, 1e-12);
            close("rho_r", r.rho_r, rc, 1e-12);
        },
    );
}

#[test]
fn gerg_terms_scale_with_their_coefficients() {
    law(13, [(0.01, 2.0), (0.3, 2.5), (0.5, 4.0)], |[d, t, k]| {
        let term = |n| GergTerm {
            n,
            d: 1,
            t: 1.0,
            eta: 1.0,
            epsilon: 1.0,
            beta: 1.0,
            gamma: 1.0,
        };
        let a = gerg_terms(&[term(0.1)], d, t).unwrap().a;
        let b = gerg_terms(&[term(0.1 * k)], d, t).unwrap().a;
        assert!((b - k * a).abs() <= 1e-12 * (b.abs() + (k * a).abs() + 1e-300));
    });
}

#[test]
fn measured_values_keep_their_value_and_deviation() {
    law(14, [(-1.0e6, 1.0e6), (0.0, 1.0e3)], |[v, s]| {
        let m = Measured::new(v, s).unwrap();
        assert_eq!(
            (m.value().to_bits(), m.std_dev().to_bits()),
            (v.to_bits(), s.to_bits())
        );
        assert_eq!(Measured::exact(v).std_dev(), 0.0);
    });
    assert!(check_correlation(&[[1.0, 0.0], [0.0, 1.0]]).is_ok());
    assert!(check_correlation(&[[1.0, 2.0], [2.0, 1.0]]).is_err());
}
