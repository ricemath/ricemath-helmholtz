//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_helmholtz::ancillary::{
    ancillary_liquid_density_dt, ancillary_pressure_dt, ancillary_vapor_density_dt,
    surface_tension, surface_tension_dt,
};
use ricemath_helmholtz::batch::{ancillary_liquid_density_batch, surface_tension_batch};
use ricemath_helmholtz::critical::{
    critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal,
};
use ricemath_helmholtz::density::spinodal_densities;
use ricemath_helmholtz::flash::{flash_ph, flash_pq, flash_ps, flash_tq, flash_trho};
use ricemath_helmholtz::gerg::{GergTerm, gerg_terms};
use ricemath_helmholtz::ideal::sinh_cosh_terms;
use ricemath_helmholtz::mixture::{
    Component, DeparturePair, GergPair, LjPair, PureCritical, Reducing, departure, mixture_alpha,
    mixture_alpha_departure, reducing_gerg, reducing_lj,
};
use ricemath_helmholtz::residual::{DoubleExpTerm, double_exp_terms};
use ricemath_helmholtz::saturation::{saturation_slopes, vaporization};
use ricemath_helmholtz::saturation_p::{ancillary_temperature, saturation_p_from_ancillary};
use ricemath_helmholtz::state::state_derived;
use ricemath_helmholtz::virial::{
    joule_thomson_inversion_zero_density, joule_thomson_zero_density, virial_b_dt,
};
use ricemath_helmholtz::water_melting::{
    IceForm, melting_pressure, melting_range, sublimation_pressure,
};
use ricemath_helmholtz::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

// A made-up fluid, not a real one. It has the shape of the test fluids of `tests/fixtures/cases.tsv`.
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
const GAUSS: [GaussTerm<f64>; 1] = [GaussTerm {
    n: 0.05,
    d: 1,
    t: 1.0,
    eta: 20.0,
    beta: 150.0,
    gamma: 1.2,
    epsilon: 1.0,
}];
const NONANALYTIC: [NonAnalyticTerm<f64>; 1] = [NonAnalyticTerm {
    n: -0.01,
    a: 3.5,
    b: 0.85,
    beta: 0.3,
    big_a: 0.32,
    big_b: 0.2,
    big_c: 28.0,
    big_d: 700.0,
}];
const LIQUID: [AncillaryTerm<f64>; 4] = [
    AncillaryTerm { n: 1.8, t: 0.35 },
    AncillaryTerm { n: 0.8, t: 0.8 },
    AncillaryTerm { n: -0.3, t: 2.0 },
    AncillaryTerm { n: 0.1, t: 4.0 },
];
const VAPOR: [AncillaryTerm<f64>; 4] = [
    AncillaryTerm { n: -6.0, t: 1.0 },
    AncillaryTerm { n: 1.5, t: 1.5 },
    AncillaryTerm { n: -1.2, t: 2.5 },
    AncillaryTerm { n: -3.0, t: 5.0 },
];

/// Density fits that match the made-up fluid near its critical point.
const FIT_LIQUID: [AncillaryTerm<f64>; 2] = [
    AncillaryTerm { n: 0.8, t: 0.35 },
    AncillaryTerm { n: 0.3, t: 1.0 },
];
const FIT_VAPOR: [AncillaryTerm<f64>; 2] = [
    AncillaryTerm { n: -3.0, t: 0.5 },
    AncillaryTerm { n: -1.0, t: 1.0 },
];

fn ideal() -> Ideal<'static, f64> {
    Ideal {
        a1: -3.0,
        a2: 4.5,
        c: 2.5,
        power: &[],
        planck: &PLANCK,
    }
}

fn residual(with_extra: bool) -> Residual<'static, f64> {
    Residual {
        power: &POWER,
        gauss: if with_extra { &GAUSS } else { &[] },
        nonanalytic: if with_extra { &NONANALYTIC } else { &[] },
    }
}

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
        ideal: ideal(),
        residual: residual(false),
    }
}

#[test]
fn terms_and_parts() {
    sweeps! {
        alpha0(d = 0.5, t = 1.2) => alpha0(&ideal(), d, t);
        alphar(d = 0.5, t = 1.2) => alphar(&residual(true), d, t);
        power_terms(d = 0.5, t = 1.2) => power_terms(&POWER, d, t);
        gauss_terms(d = 0.5, t = 1.2) => gauss_terms(&GAUSS, d, t);
        nonanalytic_terms(d = 0.5, t = 1.2) => nonanalytic_terms(&NONANALYTIC, d, t);
        sinh_cosh_terms(v = 1.0, th = 2.0, t = 1.2) => sinh_cosh_terms(
            &[PlanckEinstein { v, theta: th }], &[PlanckEinstein { v, theta: th }], t);
        double_exp_terms(n = 0.1, g = 0.5, d = 0.5, t = 1.2) => double_exp_terms(
            &[DoubleExpTerm { n, d: 1, t: 1.0, ld: 1, gd: g, lt: 1, gt: g }], d, t);
        gerg_terms(n = 0.1, e = 1.0, d = 0.5, t = 1.2) => gerg_terms(
            &[GergTerm { n, d: 1, t: 1.0, eta: e, epsilon: 1.0, beta: 1.0, gamma: 1.0 }], d, t);
    }
}

#[test]
fn state_density_and_virial() {
    sweeps! {
        state(t = 300.0, r = 1000.0) => state(&fluid(), t, r);
        state_derived(t = 300.0, r = 1000.0) => state_derived(&fluid(), t, r);
        density_pt(p = 1.0e5, t = 300.0) => density_pt(&fluid(), p, t, Phase::Stable);
        spinodal_densities(t = 350.0) => spinodal_densities(&fluid(), t);
        virial_b(t = 300.0) => virial_b(&fluid(), t);
        virial_c(t = 300.0) => virial_c(&fluid(), t);
        virial_b_dt(t = 300.0) => virial_b_dt(&fluid(), t);
        joule_thomson_zero_density(t = 300.0) => joule_thomson_zero_density(&fluid(), t);
        boyle_temperature(lo = 200.0, hi = 3000.0) => boyle_temperature(&fluid(), lo, hi);
        joule_thomson_inversion_zero_density(lo = 200.0, hi = 3000.0)
            => joule_thomson_inversion_zero_density(&fluid(), lo, hi);
    }
}

#[test]
fn saturation_and_flash() {
    sweeps! {
        saturation_t(t = 364.0, l = 7926.7, v = 1337.25) => saturation_t(&fluid(), t, l, v);
        vaporization(t = 364.0, l = 7926.7, v = 1337.25) => vaporization(&fluid(), t, l, v);
        saturation_slopes(t = 364.0, l = 7926.7, v = 1337.25)
            => saturation_slopes(&fluid(), t, l, v);
        saturation_p(p = 1.0e6, t = 364.0, l = 7926.7, v = 1337.25)
            => saturation_p(&fluid(), p, t, l, v);
        flash_pt(p = 1.0e6, t = 500.0) => flash_pt(&fluid(), p, t);
        flash_ph(p = 1.0e7, h = flash_pt(&fluid(), 1.0e7, 500.0).unwrap().state.h, lo = 300.0, hi = 700.0) => flash_ph(&fluid(), p, h, lo, hi);
        flash_ps(p = 1.0e7, s = flash_pt(&fluid(), 1.0e7, 500.0).unwrap().state.s, lo = 300.0, hi = 700.0) => flash_ps(&fluid(), p, s, lo, hi);
        flash_tq(t = 364.0, q = 0.5, l = 7926.7, v = 1337.25) => flash_tq(&fluid(), t, q, l, v);
        flash_pq(p = 1.0e6, q = 0.5, t = 364.0, l = 7926.7, v = 1337.25)
            => flash_pq(&fluid(), p, q, t, l, v);
        flash_trho(t = 364.0, r = 3000.0, l = 7926.7, v = 1337.25)
            => flash_trho(&fluid(), t, r, l, v);
        critical_point(t = 408.0, r = 5200.0) => critical_point(&fluid(), t, r);
        saturation_t_from_ancillary(t = 364.0)
            => saturation_t_from_ancillary(&fluid(), &FIT_LIQUID, &FIT_VAPOR, t);
        saturation_t_from_spinodal(t = 350.0) => saturation_t_from_spinodal(&fluid(), t);
    }
}

#[test]
fn ancillary_and_water() {
    sweeps! {
        ancillary_pressure(c = 250.0, p = 2.0e6, t = 200.0) => ancillary_pressure(&VAPOR, c, p, t);
        ancillary_liquid_density(c = 250.0, p = 300.0, t = 200.0)
            => ancillary_liquid_density(&LIQUID, c, p, t);
        ancillary_vapor_density(c = 250.0, p = 300.0, t = 200.0)
            => ancillary_vapor_density(&VAPOR, c, p, t);
        surface_tension(c = 250.0, t = 200.0) => surface_tension(&LIQUID, c, t);
        ancillary_pressure_dt(c = 250.0, p = 2.0e6, t = 200.0)
            => ancillary_pressure_dt(&VAPOR, c, p, t);
        ancillary_liquid_density_dt(c = 250.0, p = 300.0, t = 200.0)
            => ancillary_liquid_density_dt(&LIQUID, c, p, t);
        ancillary_vapor_density_dt(c = 250.0, p = 300.0, t = 200.0)
            => ancillary_vapor_density_dt(&VAPOR, c, p, t);
        surface_tension_dt(c = 250.0, t = 200.0) => surface_tension_dt(&LIQUID, c, t);
        ancillary_temperature(c = 404.0, p = 5.0e6, lo = 150.0, q = 1.0e5)
            => ancillary_temperature(&VAPOR, c, p, lo, q);
        saturation_p_from_ancillary(lo = 150.0, p = 1.0e5)
            => saturation_p_from_ancillary(&fluid(), &VAPOR, &LIQUID, &VAPOR, lo, p);
        ancillary_liquid_density_batch(c = 250.0, p = 300.0, a = 200.0, b = 210.0) => {
            let mut out = [Ok(0.0); 2];
            ancillary_liquid_density_batch(&LIQUID, c, p, &[a, b], &mut out).map_err(|e| format!("{e:?}"))?;
            out.into_iter().collect::<Result<Vec<f64>, Error>>().map_err(|e| format!("{e:?}"))
        };
        surface_tension_batch(c = 250.0, a = 200.0, b = 210.0) => {
            let mut out = [Ok(0.0); 2];
            surface_tension_batch(&LIQUID, c, &[a, b], &mut out).map_err(|e| format!("{e:?}"))?;
            out.into_iter().collect::<Result<Vec<f64>, Error>>().map_err(|e| format!("{e:?}"))
        };
        water_viscosity(t = 300.0, r = 1000.0) => water_viscosity(t, r);
        water_conductivity(t = 300.0, r = 1000.0) => water_conductivity(t, r);
        water_viscosity_enhanced(t = 300.0, r = 1000.0, d = 1.0e-6, e = 1.0e-6)
            => water_viscosity_enhanced(t, r, d, e);
        water_conductivity_enhanced(t = 300.0, r = 1000.0, cp = 4200.0, cv = 4000.0, mu = 0.001, d = 1.0e-6)
            => water_conductivity_enhanced(t, r, &WaterConductivityCritical {
                cp, cv, viscosity: mu, drho_dp: d, drho_dp_ref: 1.0e-6 });
        sublimation_pressure(t = 250.0) => sublimation_pressure(t);
        melting_pressure(t = 260.0) => melting_pressure(IceForm::Ih, t);
        melting_pressure_vi(t = 300.0) => melting_pressure(IceForm::VI, t);
    }
    for ice in [
        IceForm::Ih,
        IceForm::III,
        IceForm::V,
        IceForm::VI,
        IceForm::VII,
    ] {
        let (lo, hi) = melting_range::<f64>(ice);
        assert!(lo < hi, "melting_range {ice:?}");
    }
}

#[test]
fn mixtures() {
    let pure = [
        PureCritical {
            t_c: 300.0,
            rho_c: 8000.0,
        },
        PureCritical {
            t_c: 400.0,
            rho_c: 5000.0,
        },
    ];
    let comps = || {
        [0, 1].map(|i| Component {
            critical: pure[i],
            ideal: ideal(),
            residual: residual(false),
        })
    };
    let gp = [GergPair {
        beta_t: 1.0,
        gamma_t: 1.0,
        beta_v: 1.0,
        gamma_v: 1.0,
    }];
    let lj = [LjPair {
        zeta_t: 0.0,
        zeta_v: 0.0,
    }];
    let dp = || {
        [DeparturePair {
            f: 1.0,
            power: &POWER[..2],
            gerg: &[],
        }]
    };
    sweeps! {
        reducing_gerg(a = 0.3, b = 0.7) => {
            let (mut dt, mut dr) = ([0.0; 2], [0.0; 2]);
            reducing_gerg(&[a, b], &pure, &gp, &mut dt, &mut dr)
        };
        reducing_lj(a = 0.3, b = 0.7) => {
            let (mut dt, mut dr) = ([0.0; 2], [0.0; 2]);
            reducing_lj(&[a, b], &pure, &lj, &mut dt, &mut dr)
        };
        departure(a = 0.3, b = 0.7, d = 0.5, t = 1.2) => {
            let mut dx = [0.0; 2];
            departure(&[a, b], &dp(), d, t, &mut dx)
        };
        mixture_alpha(a = 0.3, b = 0.7, tr = 350.0, rr = 6000.0, d = 0.5, t = 1.2) => {
            let (mut i, mut r) = ([0.0; 2], [0.0; 2]);
            mixture_alpha(&[a, b], &comps(), Reducing { t_r: tr, rho_r: rr }, d, t, &mut i, &mut r)
        };
        mixture_alpha_departure(a = 0.3, b = 0.7, tr = 350.0, rr = 6000.0, d = 0.5, t = 1.2) => {
            let (mut i, mut r) = ([0.0; 2], [0.0; 2]);
            mixture_alpha_departure(
                &[a, b], &comps(), Reducing { t_r: tr, rho_r: rr }, &dp(), d, t, &mut i, &mut r)
        };
    }
}

#[test]
fn wrong_lengths_and_empty_lists() {
    let f = fluid();
    let mut out = [Ok(0.0); 3];
    assert!(ancillary_liquid_density_batch(&LIQUID, 250.0, 300.0, &[200.0], &mut out).is_err());
    assert!(surface_tension_batch(&LIQUID, 250.0, &[200.0, 210.0], &mut out[..1]).is_err());
    assert!(surface_tension_batch(&LIQUID, 250.0, &[], &mut []).is_ok());
    for result in [
        ancillary_pressure(&[], 250.0, 2.0e6, 200.0),
        ancillary_liquid_density(&[], 250.0, 300.0, 200.0),
        ancillary_vapor_density(&[], 250.0, 300.0, 200.0),
        surface_tension(&[], 250.0, 200.0),
        ancillary_temperature(&[], 404.0, 5.0e6, 150.0, 1.0e5),
    ] {
        assert!(result.is_ok_and(|v: f64| !v.is_nan()) || result.is_err());
    }
    assert!(!power_terms::<f64>(&[], 0.5, 1.2).is_ok_and(|d| d.a.is_nan()));
    assert!(!gauss_terms::<f64>(&[], 0.5, 1.2).is_ok_and(|d| d.a.is_nan()));
    assert!(!nonanalytic_terms::<f64>(&[], 0.5, 1.2).is_ok_and(|d| d.a.is_nan()));
    assert!(!sinh_cosh_terms::<f64>(&[], &[], 1.2).is_ok_and(|d| d.a.is_nan()));
    assert!(!double_exp_terms::<f64>(&[], 0.5, 1.2).is_ok_and(|d| d.a.is_nan()));
    assert!(!gerg_terms::<f64>(&[], 0.5, 1.2).is_ok_and(|d| d.a.is_nan()));
    let pure = [PureCritical {
        t_c: 300.0,
        rho_c: 8000.0,
    }; 2];
    let (mut dt, mut dr) = ([0.0; 2], [0.0; 2]);
    for (x, pairs) in [
        (&[][..], 0),
        (&[1.0][..], 0),
        (&[0.5, 0.5][..], 0),
        (&[0.5, 0.5][..], 2),
    ] {
        let gp = vec![
            GergPair {
                beta_t: 1.0,
                gamma_t: 1.0,
                beta_v: 1.0,
                gamma_v: 1.0
            };
            pairs
        ];
        let r = catch_unwind(AssertUnwindSafe(|| {
            reducing_gerg(x, &pure, &gp, &mut dt, &mut dr)
        }));
        assert!(
            r.is_ok_and(|v| v.is_err()),
            "reducing_gerg length {} {pairs}",
            x.len()
        );
    }
    let mut short = [0.0; 1];
    let r = reducing_lj(
        &[0.5, 0.5],
        &pure,
        &[LjPair {
            zeta_t: 0.0,
            zeta_v: 0.0,
        }],
        &mut short,
        &mut dr,
    );
    assert!(r.is_err());
    let mut dx = [0.0; 1];
    assert!(departure(&[0.5, 0.5], &[], 0.5, 1.2, &mut dx).is_err());
    assert!(f.check().is_ok());
}

// not here: batch_kernel: reports the name of the kernel, takes no number
// not here: force_scalar_kernel: switches the kernel, takes a flag and no number
// not here: check: validates a fluid, an ideal part or a residual part, takes no number
// not here: zero: makes a value of Derivs with no argument
// not here: plus: adds two Derivs, no special input of its own
// not here: to_array: copies a result to an array, takes no argument
// not here: error_kind: C function of the header, maps an error to a code
// not here: error_kind_name: C function of the header, gives a text
// not here: note_text: C function of the header, gives a text
// not here: version: C function of the header, gives a text
