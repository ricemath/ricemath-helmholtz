//! Exact ideal-gas boundaries for the flash mutation regressions.
use ricemath_helmholtz::flash::{FlashPhase, flash_ph, flash_ps, flash_pt};
use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};

fn gas() -> Fluid<'static, f64> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 2.0,
        p_crit: 2.0,
        rho_crit: 1.0,
        rho_max: 16.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.0,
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

/// Given exact critical coordinates, when PT runs, then equality uses the lower phase.
#[test]
fn critical_equalities() {
    let f = gas();
    for (p, t, phase) in [
        (4.0, 2.0, FlashPhase::Liquid),
        (2.0, 4.0, FlashPhase::Vapor),
        (1.0, 1.0, FlashPhase::Vapor),
        (4.0, 4.0, FlashPhase::Supercritical),
    ] {
        assert_eq!(flash_pt(&f, p, t).unwrap().phase, phase);
    }
}

/// Given an equal bracket, when PH or PS runs, then validation rejects `t_hi`.
#[test]
fn equal_temperature_bracket() {
    let f = gas();
    for result in [
        flash_ph(&f, 4.0, 4.0, 2.0, 2.0),
        flash_ps(&f, 4.0, 0.0, 2.0, 2.0),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "t_hi", .. })
        ));
    }
}

/// Given exact endpoint targets, when PH/PS runs, then the endpoint bits survive.
#[test]
fn endpoint_and_sign_brackets() {
    let f = gas();
    for t in [2.0, 2.25, 2.75, 3.0, 3.25, 3.75, 4.0] {
        let st = state(&f, t, 4.0 / t).unwrap();
        for r in [
            flash_ph(&f, 4.0, st.h, 2.0, 4.0),
            flash_ps(&f, 4.0, st.s, 2.0, 4.0),
        ] {
            let r = r.unwrap();
            assert_eq!(r.t.to_bits(), t.to_bits());
            assert_eq!(r.rho.to_bits(), (4.0 / t).to_bits());
            assert!(r.quality.is_none());
        }
    }
    for target in [2.0, 10.0] {
        assert!(matches!(
            flash_ph(&f, 4.0, target, 2.0, 4.0),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given decreasing enthalpy, when bisected, then the positive lower residual is retained.
#[test]
fn decreasing_enthalpy_bracket() {
    let mut f = gas();
    // Finite negative heat capacities are accepted caller data; cp/cv remains positive.
    f.ideal.c = -2.0;
    for t in [2.25, 2.75, 3.25, 3.75] {
        let st = state(&f, t, 4.0 / t).unwrap();
        let r = flash_ph(&f, 4.0, st.h, 2.0, 4.0).unwrap();
        assert_eq!(r.t.to_bits(), t.to_bits());
        assert!(r.quality.is_none());
    }
}
