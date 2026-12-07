//! scratch
use ricemath_helmholtz::{Fluid, Float, Ideal, Phase, PowerTerm, Residual, density_pt, saturation_p};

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
    let mut hits = 0;
    for k in 1..60 {
        let p = c(1.0 / 3.0 * (1.0 - (0.5f64).powi(k)));
        for i in 0..400u32 {
            let t = c(0.2 + f64::from(i) * 0.002);
            let (Ok(l), Ok(v)) = (density_pt(&f, p, t, Phase::Liquid), density_pt(&f, p, t, Phase::Vapor)) else { continue };
            if l - v <= c(1024.0) * T::EPSILON * l { continue; }
            if let Ok(s) = saturation_p(&f, p, t, l, v) {
                if s.rho_l - s.rho_v <= c(1024.0) * T::EPSILON * s.rho_l {
                    hits += 1;
                    if hits < 20 { println!("HIT k={k} i={i} {:?} {:?} {:?} t={:?}", p, l, v, s); }
                }
            }
        }
    }
    println!("hits {hits}");
}

#[test]
fn scratch() {
    scan::<f64>(&POWER);
    let p32: Vec<PowerTerm<f32>> = POWER.iter().map(|q| PowerTerm { n: q.n as f32, d: q.d, t: q.t as f32, l: q.l, gamma: q.gamma as f32 }).collect();
    scan::<f32>(&p32);
}
