//! scratch
use ricemath_helmholtz::{Fluid, Float, Ideal, Phase, PowerTerm, Residual, density_pt};

const POWER: [PowerTerm<f64>; 2] = [
    PowerTerm { n: -1.0, d: 1, t: 1.0, l: 0, gamma: 0.0 },
    PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
];

fn scan<T: Float + core::fmt::Debug>(power: &[PowerTerm<T>]) {
    let c = |x: f64| T::from_f64(x);
    let f = Fluid {
        t_red: c(1.0), rho_red: c(1.0), r: c(1.0), molar_mass: c(1.0),
        t_crit: c(1.0), p_crit: c(1.0 / 3.0), rho_crit: c(1.0), rho_max: c(4.0),
        ideal: Ideal { a1: c(0.0), a2: c(0.0), c: c(1.5), power: &[], planck: &[] },
        residual: Residual { power, gauss: &[], nonanalytic: &[] },
    };
    for i in 1..200u32 {
        for j in 1..200u32 {
            let t = c(0.3 + f64::from(i) * 0.005);
            let p = c(0.4 * f64::from(j) / 200.0);
            for ph in [Phase::Liquid, Phase::Vapor] {
                println!("R {i} {j} {:?} {:?}", ph, density_pt(&f, p, t, ph).ok());
            }
        }
    }
}

#[test]
fn scratch() {
    scan::<f64>(&POWER);
    let p32: Vec<PowerTerm<f32>> = POWER.iter().map(|q| PowerTerm { n: q.n as f32, d: q.d, t: q.t as f32, l: q.l, gamma: q.gamma as f32 }).collect();
    scan::<f32>(&p32);
}
