//! Given generated mpmath references and made-up coefficients, when the departure functions
//! run, then values and derivatives agree, zero cases are exact and bad inputs give errors.
use ricemath_helmholtz::gerg::GergTerm;
use ricemath_helmholtz::mixture::{
    Component, DeparturePair, PureCritical, Reducing, departure, mixture_alpha,
    mixture_alpha_departure,
};
use ricemath_helmholtz::{Derivs, Error, Float, Ideal, PowerTerm, Residual};

const TABLE: &str = include_str!("data/departure.tsv");
const CASES: [(&str, &[f64]); 3] = [
    ("binary", &[0.25, 0.75]),
    ("ternary", &[0.25, 0.375, 0.375]),
    ("pure", &[1.0, 0.0]),
];

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

struct Terms<T> {
    power: Vec<PowerTerm<T>>,
    gerg: Vec<GergTerm<T>>,
}

fn power<T: Float>(n: f64, d: u32, tp: f64, l: u32, gamma: f64) -> PowerTerm<T> {
    PowerTerm {
        n: t(n),
        d,
        t: t(tp),
        l,
        gamma: t(gamma),
    }
}

fn gauss<T: Float>(n: f64, d: u32, tp: f64, [eta, epsilon, beta, gamma]: [f64; 4]) -> GergTerm<T> {
    GergTerm {
        n: t(n),
        d,
        t: t(tp),
        eta: t(eta),
        epsilon: t(epsilon),
        beta: t(beta),
        gamma: t(gamma),
    }
}

fn generalized<T: Float>() -> Terms<T> {
    Terms {
        power: vec![power(0.5, 1, 0.25, 0, 0.0), power(-0.25, 2, 1.5, 1, 1.0)],
        gerg: vec![gauss(0.75, 2, 1.25, [1.0, 0.5, 0.25, 0.5])],
    }
}

fn specific<T: Float>() -> Terms<T> {
    Terms {
        power: vec![power(-0.375, 3, 0.75, 0, 0.0)],
        gerg: vec![
            gauss(0.25, 1, 2.5, [0.75, 0.25, 1.5, 0.5]),
            gauss(-0.5, 4, 1.0, [0.0; 4]),
        ],
    }
}

fn pair<T: Float>(f: f64, terms: &Terms<T>) -> DeparturePair<'_, T> {
    DeparturePair {
        f: t(f),
        power: &terms.power,
        gerg: &terms.gerg,
    }
}

/// Pairs (0,1) and (0,2) share the generalized terms; (1,2) has its own.
fn pairs<'a, T: Float>(n: usize, g: &'a Terms<T>, s: &'a Terms<T>) -> Vec<DeparturePair<'a, T>> {
    let mut all = vec![pair(0.75, g), pair(-0.5, g), pair(1.0, s)];
    all.truncate(n * (n - 1) / 2);
    all
}

fn want(case: &str, name: &str, index: usize) -> f64 {
    let index = index.to_string();
    TABLE
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() == 5 && f[1] == case && f[2] == name && f[3] == index)
        .map(|f| f[4].parse().unwrap())
        .unwrap()
}

fn close<T: Float>(got: T, want: f64, what: &str) {
    let bound = 64.0 * T::EPSILON.to_f64() * want.abs().max(1.0);
    let got = got.to_f64();
    assert!((got - want).abs() <= bound, "{what}: {got} != {want}");
}

fn references<T: Float>() {
    let (g, s) = (generalized::<T>(), specific::<T>());
    for (case, fractions) in CASES {
        let x: Vec<T> = fractions.iter().map(|&v| t(v)).collect();
        let mut dx = vec![t::<T>(9.0); x.len()];
        let r = departure(&x, &pairs(x.len(), &g, &s), t(0.5), t(1.25), &mut dx).unwrap();
        for (k, v) in r.to_array().into_iter().enumerate() {
            close(v, want(case, "alpha", k), case);
        }
        for (i, v) in dx.into_iter().enumerate() {
            close(v, want(case, "dx", i), case);
        }
    }
}

#[test]
fn departure_matches_mpmath() {
    references::<f64>();
    references::<f32>();
}

#[test]
fn zero_factor_and_pure_composition_give_exactly_zero() {
    let (g, s) = (generalized::<f64>(), specific::<f64>());
    let zero = [pair(0.0, &g), pair(0.0, &g), pair(0.0, &s)];
    let mut dx = [9.0; 3];
    let r = departure(&[0.25, 0.375, 0.375], &zero, 0.5, 1.25, &mut dx).unwrap();
    assert_eq!(r.to_array(), [0.0; 6]);
    assert_eq!(dx, [0.0; 3]);
    let r = departure(&[0.0, 1.0, 0.0], &pairs(3, &g, &s), 0.5, 1.25, &mut dx).unwrap();
    assert_eq!(r.to_array(), [0.0; 6]);
    assert_eq!(dx[1], 0.0);
    let r = departure::<f64>(&[1.0], &[], 0.0, 1.25, &mut [9.0]).unwrap();
    assert_eq!(r, Derivs::zero());
}

#[test]
fn mixture_energy_with_departure() {
    let (g, s) = (generalized::<f64>(), specific::<f64>());
    let own = [power(0.5, 1, 0.5, 0, 0.0)];
    let part = Component {
        critical: PureCritical {
            t_c: 300.0,
            rho_c: 5000.0,
        },
        ideal: Ideal {
            a1: 0.5,
            a2: -0.25,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &own,
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let reducing = Reducing {
        t_r: 320.0,
        rho_r: 5120.0,
    };
    let (x, parts) = ([0.25, 0.75], [part, part]);
    let (mut i0, mut r0, mut i1, mut r1) = ([0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]);
    let base = mixture_alpha(&x, &parts, reducing, 0.5, 1.25, &mut i0, &mut r0).unwrap();
    let none = [pair(0.0, &g)];
    let same = mixture_alpha_departure(
        &x, &parts, reducing, &none, 0.5, 1.25, &mut i1, &mut r1,
    )
    .unwrap();
    assert_eq!((same, i1, r1), (base, i0, r0));
    let with = mixture_alpha_departure(
        &x,
        &parts,
        reducing,
        &pairs(2, &g, &s),
        0.5,
        1.25,
        &mut i1,
        &mut r1,
    )
    .unwrap();
    assert_eq!((with.ideal, i1), (base.ideal, i0));
    let base_r = base.residual.to_array();
    for (k, v) in with.residual.to_array().into_iter().enumerate() {
        close(v, base_r[k] + want("binary", "alpha", k), "residual");
    }
    for i in 0..2 {
        close(r1[i], r0[i] + want("binary", "dx", i), "residual_dx");
    }
}

fn name(e: Result<Derivs<f64>, Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_inputs() {
    let g = generalized::<f64>();
    let one = [pair(1.0, &g)];
    let x = [0.5, 0.5];
    let mut dx = [0.0; 2];
    assert_eq!(name(departure(&x, &[], 0.5, 1.0, &mut dx)), "pairs");
    assert_eq!(name(departure(&x, &one, 0.5, 1.0, &mut [0.0])), "dx");
    assert_eq!(name(departure(&[0.5, 0.6], &one, 0.5, 1.0, &mut dx)), "x");
    assert_eq!(name(departure(&x, &one, -1.0, 1.0, &mut dx)), "delta");
    assert_eq!(name(departure(&x, &one, 0.5, 0.0, &mut dx)), "tau");
    let bad = [pair(f64::NAN, &g)];
    assert_eq!(name(departure(&x, &bad, 0.5, 1.0, &mut dx)), "f");
}
