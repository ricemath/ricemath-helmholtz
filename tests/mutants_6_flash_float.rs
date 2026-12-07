//! scratch
use ricemath_helmholtz::flash::{flash_ph, flash_ps};
use ricemath_helmholtz::{Fluid, Float, Ideal, Phase, PowerTerm, Residual, density_pt, saturation_p, state};

#[test]
fn scratch() {
    let power = [
        PowerTerm { n: -1.0_f32, d: 1, t: 1.0, l: 0, gamma: 0.0 },
        PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
    ];
    let f = Fluid {
        t_red: 1.0_f32, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
        t_crit: 1.0, p_crit: 1.0 / 3.0, rho_crit: 1.0, rho_max: 4.0,
        ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
        residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
    };
    for (k, i) in [(26u32, 170u32), (32, 171), (137, 179)] {
        let p = <f32 as Float>::from_f64(0.2 + f64::from(k) * 0.00066);
        let t = <f32 as Float>::from_f64(0.6 + f64::from(i) * 0.002);
        let l = density_pt(&f, p, t, Phase::Liquid).unwrap();
        let v = density_pt(&f, p, t, Phase::Vapor).unwrap();
        let s = saturation_p(&f, p, t, l, v).unwrap();
        let st = state(&f, s.t, s.rho_l).unwrap();
        println!("P {} {} {:?}", p.to_bits(), t.to_bits(), s);
        println!("PH {:?}", flash_ph(&f, p, st.h, t, 0.99));
        println!("PS {:?}", flash_ps(&f, p, st.s, t, 0.99));
    }
}
