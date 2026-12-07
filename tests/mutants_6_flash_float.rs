//! Regressions for the sixth mutation group: the coexistence guard of the PH/PS flash.
use ricemath_helmholtz::flash::{flash_ph, flash_ps};
use ricemath_helmholtz::{
    Fluid, Float, Ideal, Phase, PowerTerm, Residual, density_pt, saturation_p, state,
};

/// A made-up van der Waals-like fluid with a two-phase region below `t_crit = 1`.
fn fluid(power: &[PowerTerm<f32>]) -> Fluid<'_, f32> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 1.0,
        p_crit: 1.0 / 3.0,
        rho_crit: 1.0,
        rho_max: 4.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.5,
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

/// Given f32 inputs where `saturation_p` collapses to a trivial pair (`rho_l` nearly equal to
/// `rho_v`) at a temperature inside the bracket, when PH or PS runs, then the flash does not
/// report that trivial pair as a coexistence result.
#[test]
fn trivial_saturation_pair_is_not_coexistence() {
    let power = [
        PowerTerm {
            n: -1.0_f32,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
    ];
    let f = fluid(&power);
    // Inputs found by a scan over (p, t0); the first grid temperature of the flash is t0.
    for (p, t0) in [(0.21716, 0.94), (0.22112, 0.942), (0.29042, 0.958)] {
        let p = <f32 as Float>::from_f64(p);
        let t0 = <f32 as Float>::from_f64(t0);
        let l = density_pt(&f, p, t0, Phase::Liquid).unwrap();
        let v = density_pt(&f, p, t0, Phase::Vapor).unwrap();
        let sat = saturation_p(&f, p, t0, l, v).unwrap();
        // Precondition: the pair is trivial and lies inside the bracket [t0, 0.99].
        assert!(sat.rho_l - sat.rho_v < 1.0e-4 * sat.rho_l);
        assert!(sat.t >= t0 && sat.t <= 0.99);
        let st = state(&f, sat.t, sat.rho_l).unwrap();
        for r in [
            flash_ph(&f, p, st.h, t0, 0.99),
            flash_ps(&f, p, st.s, t0, 0.99),
        ] {
            assert!(
                !matches!(r, Ok(x) if x.t.to_bits() == sat.t.to_bits() && x.quality.is_some()),
                "trivial pair accepted: {r:?}"
            );
        }
    }
}
