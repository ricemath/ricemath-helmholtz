//! scratch
use ricemath_helmholtz::{Fluid, Ideal, Phase, PowerTerm, Residual, density_pt};
#[test]
fn sweep() {
    let mut h: u64 = 1469598103934665603;
    let mut errs = 0;
    for n in [-3.0, -1.0, -0.3, 0.3, 1.0, 2.0, 4.0] {
        let power = [PowerTerm { n, d: 1, t: 0.0, l: 0, gamma: 0.0 }];
        let f = Fluid { t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0, t_crit: 1.0, p_crit: 1.0, rho_crit: 1.0, rho_max: 64.0,
            ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.0, power: &[], planck: &[] },
            residual: Residual { power: &power, gauss: &[], nonanalytic: &[] } };
        for k in 1..3000u32 {
            let p = f64::from(k) * 0.0137;
            for (t, ph) in [(0.7, Phase::Vapor), (1.0, Phase::Vapor), (0.7, Phase::Liquid), (1.3, Phase::Liquid)] {
                match density_pt(&f, p, t, ph) { Ok(r) => { h = (h ^ r.to_bits()).wrapping_mul(1099511628211); } Err(_) => errs += 1 }
            }
        }
    }
    eprintln!("HASH {h} ERRS {errs}");
}
