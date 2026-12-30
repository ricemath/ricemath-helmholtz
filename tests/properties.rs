//! probe
use ricemath_helmholtz::*;
#[test]
fn p() {
    let f = Fluid { t_red: 400.0, rho_red: 5000.0, r: 8.314462661743164, molar_mass: 0.05, t_crit: 404.4533, p_crit: 5036424.5, rho_crit: 5178.604, rho_max: 30000.0,
        ideal: Ideal { a1: -3.0, a2: 4.5, c: 2.5, power: &[], planck: &[PlanckEinstein { v: 1.2, theta: 1.8 }, PlanckEinstein { v: 0.6, theta: 4.7 }] },
        residual: Residual { power: &[PowerTerm{n:0.35,d:1,t:0.25,l:0,gamma:0.0},PowerTerm{n:-1.73,d:1,t:1.5,l:0,gamma:0.0},PowerTerm{n:0.48,d:2,t:1.0,l:0,gamma:0.0},PowerTerm{n:-0.0993,d:3,t:0.0,l:0,gamma:0.0},PowerTerm{n:0.001,d:8,t:0.0,l:0,gamma:0.0},PowerTerm{n:-0.04,d:2,t:2.0,l:1,gamma:1.0},PowerTerm{n:0.015,d:3,t:3.0,l:2,gamma:1.0},PowerTerm{n:-0.002,d:1,t:4.0,l:3,gamma:1.3}], gauss: &[], nonanalytic: &[] } };
    let s = saturation_t(&f, 364.0, 7926.7, 1337.25).unwrap();
    println!("{s:?}");
    for q in [0.0, 0.5, 1.0] { println!("{:?}", flash::flash_tq(&f, 364.0, q, 7926.7, 1337.25)); }
    println!("{:?}", flash::flash_tq(&f, 364.0, 0.5, s.rho_l, s.rho_v));
    println!("{:?}", flash::flash_trho(&f, 364.0, 3000.0, 7926.7, 1337.25));
}
