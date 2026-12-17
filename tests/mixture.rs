//! Given generated mpmath references and made-up data, when the mixture functions run, then
//! values and derivatives agree, and bad compositions give errors.
use ricemath_helmholtz::gerg::GergTerm;
use ricemath_helmholtz::mixture::{
    Component, DeparturePair, GergPair, LjPair, PureCritical, Reducing, departure, mixture_alpha,
    mixture_alpha_departure, reducing_gerg, reducing_lj,
};
use ricemath_helmholtz::{
    Derivs, Error, Float, Ideal, IdealPower, PlanckEinstein, PowerTerm, Residual,
};

const TABLE: &str = include_str!("data/mixture.tsv");
const CASES: [(&str, &[f64]); 3] = [
    ("binary", &[0.25, 0.75]),
    ("ternary", &[0.25, 0.375, 0.375]),
    ("pure", &[1.0, 0.0]),
];

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn pure<T: Float>(n: usize) -> Vec<PureCritical<T>> {
    [(200.0, 8000.0), (300.0, 5000.0), (400.0, 3000.0)][..n]
        .iter()
        .map(|&(a, b)| PureCritical {
            t_c: t(a),
            rho_c: t(b),
        })
        .collect()
}

fn gerg<T: Float>(n: usize) -> Vec<GergPair<T>> {
    let all = [
        [1.25, 0.875, 0.75, 1.125],
        [0.875, 1.25, 1.5, 0.75],
        [1.0625, 0.9375, 0.9375, 1.0625],
    ];
    all[..n * (n - 1) / 2]
        .iter()
        .map(|p| GergPair {
            beta_t: t(p[0]),
            gamma_t: t(p[1]),
            beta_v: t(p[2]),
            gamma_v: t(p[3]),
        })
        .collect()
}

fn lj<T: Float>(n: usize) -> Vec<LjPair<T>> {
    let all = [
        (-12.5, 2f64.powi(-16)),
        (8.0, -(2f64.powi(-17))),
        (4.0, 2f64.powi(-18)),
    ];
    all[..n * (n - 1) / 2]
        .iter()
        .map(|&(a, b)| LjPair {
            zeta_t: t(a),
            zeta_v: t(b),
        })
        .collect()
}

/// Compare every row of one function and case; return the number of rows.
fn compare<T: Float>(function: &str, case: &str, got: impl Fn(&str, usize) -> T) -> usize {
    let mut rows = 0;
    for line in TABLE.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != function || f[1] != case {
            continue;
        }
        let want: f64 = f[4].parse().unwrap();
        let value = got(f[2], f[3].parse().unwrap()).to_f64();
        let bound = 64.0 * T::EPSILON.to_f64() * want.abs().max(1.0);
        assert!((value - want).abs() <= bound, "{line}: {value}");
        rows += 1;
    }
    rows
}

fn reducing<T: Float>() {
    for (case, fractions) in CASES {
        let n = fractions.len();
        let x: Vec<T> = fractions.iter().map(|&v| t(v)).collect();
        for (function, is_gerg) in [("reducing_gerg", true), ("reducing_lj", false)] {
            let (mut dt, mut drho) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            let r = if is_gerg {
                reducing_gerg(&x, &pure(n), &gerg(n), &mut dt, &mut drho)
            } else {
                reducing_lj(&x, &pure(n), &lj(n), &mut dt, &mut drho)
            }
            .unwrap();
            let rows = compare(function, case, |out, i| match out {
                "t_r" => r.t_r,
                "rho_r" => r.rho_r,
                "dt_r" => dt[i],
                _ => drho[i],
            });
            assert_eq!(rows, 2 + 2 * n);
            if case == "pure" {
                // Given x_1 = 1, then the values are those of the first component.
                assert_eq!(r.t_r, t(200.0));
                assert!((r.rho_r - t(8000.0)).abs() <= t::<T>(16000.0) * T::EPSILON);
            }
        }
    }
}

#[test]
fn reducing_f64() {
    reducing::<f64>();
}
#[test]
fn reducing_f32() {
    reducing::<f32>();
}

/// Ideal `[a1, a2, c, n, t, v, theta]` and the two residual `n` of each component.
const DATA: [([f64; 7], [f64; 2]); 3] = [
    ([0.5, -0.25, 2.5, 0.75, -0.5, 1.5, 2.0], [0.5, -1.25]),
    ([-1.0, 0.5, 3.0, -0.25, 1.5, 0.5, 1.0], [-0.75, -0.5]),
    ([0.25, 1.0, 3.5, 0.125, 2.0, 2.0, 0.5], [0.25, -1.75]),
];

fn alpha<T: Float>() {
    let data = DATA;
    let power: Vec<[IdealPower<T>; 1]> = data
        .iter()
        .map(|(a, _)| {
            [IdealPower {
                n: t(a[3]),
                t: t(a[4]),
            }]
        })
        .collect();
    let planck: Vec<[PlanckEinstein<T>; 1]> = data
        .iter()
        .map(|(a, _)| {
            [PlanckEinstein {
                v: t(a[5]),
                theta: t(a[6]),
            }]
        })
        .collect();
    let terms: Vec<[PowerTerm<T>; 2]> = data
        .iter()
        .map(|(_, n)| {
            let first = PowerTerm {
                n: t(n[0]),
                d: 1,
                t: t(0.5),
                l: 0,
                gamma: T::ZERO,
            };
            let second = PowerTerm {
                n: t(n[1]),
                d: 2,
                t: t(1.5),
                l: 1,
                gamma: T::ONE,
            };
            [first, second]
        })
        .collect();
    for (case, fractions) in CASES {
        let n = fractions.len();
        let x: Vec<T> = fractions.iter().map(|&v| t(v)).collect();
        let parts: Vec<Component<'_, T>> = (0..n)
            .map(|i| Component {
                critical: pure(3)[i],
                ideal: Ideal {
                    a1: t(data[i].0[0]),
                    a2: t(data[i].0[1]),
                    c: t(data[i].0[2]),
                    power: &power[i],
                    planck: &planck[i],
                },
                residual: Residual {
                    power: &terms[i],
                    gauss: &[],
                    nonanalytic: &[],
                },
            })
            .collect();
        let r = Reducing {
            t_r: t(320.0),
            rho_r: t(5120.0),
        };
        let (mut da0, mut dar) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let m = mixture_alpha(&x, &parts, r, t(0.5), t(1.25), &mut da0, &mut dar).unwrap();
        let rows = compare("mixture_alpha", case, |out, i| match out {
            "ideal" => m.ideal.to_array()[i],
            "residual" => m.residual.to_array()[i],
            "da0" => da0[i],
            _ => dar[i],
        });
        let present = fractions.iter().filter(|&&v| v > 0.0).count();
        assert_eq!(rows, 12 + n + present);
        if case == "pure" {
            assert!(da0[1] < -T::MAX);
        }
    }
}

#[test]
fn alpha_f64() {
    alpha::<f64>();
}
#[test]
fn alpha_f32() {
    alpha::<f32>();
}

fn name<R>(result: Result<R, Error>) -> &'static str {
    match result.err() {
        Some(Error::InvalidInput { name, .. }) => name,
        Some(_) => "other",
        None => "none",
    }
}

/// The names of the errors of the three functions for one composition.
fn names<T: Float>(x: &[f64]) -> [&'static str; 3] {
    let x: Vec<T> = x.iter().map(|&v| t(v)).collect();
    let n = x.len();
    let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let part = Component {
        critical: pure(1)[0],
        ideal: Ideal {
            a1: T::ZERO,
            a2: T::ZERO,
            c: T::ONE,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &[],
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let r = Reducing {
        t_r: T::ONE,
        rho_r: T::ONE,
    };
    let parts = vec![part; n];
    [
        name(reducing_gerg(&x, &pure(n), &gerg(n), &mut a, &mut b)),
        name(reducing_lj(&x, &pure(n), &lj(n), &mut a, &mut b)),
        name(mixture_alpha(&x, &parts, r, T::ONE, T::ONE, &mut a, &mut b)),
    ]
}

fn bad_inputs<T: Float>() {
    for x in [
        [-0.25, 1.25],
        [0.5, 0.25],
        [0.5, 0.75],
        [f64::NAN, 1.0],
        [f64::INFINITY, 0.0],
    ] {
        assert_eq!(names::<T>(&x), ["x"; 3], "{x:?}");
    }
    let x = [T::ONE, T::ZERO];
    let (mut a, mut b, mut short) = ([T::ZERO; 2], [T::ZERO; 2], [T::ZERO; 1]);
    let (p, g, l) = (pure::<T>(2), gerg::<T>(2), lj::<T>(2));
    assert_eq!(name(reducing_gerg(&x, &p[..1], &g, &mut a, &mut b)), "pure");
    assert_eq!(name(reducing_gerg(&x, &p, &[], &mut a, &mut b)), "pairs");
    assert_eq!(name(reducing_lj(&x, &p, &l, &mut short, &mut b)), "dt_dx");
    assert_eq!(name(reducing_lj(&x, &p, &l, &mut a, &mut short)), "drho_dx");
    let bad = GergPair {
        beta_v: T::ZERO,
        ..g[0]
    };
    assert_eq!(
        name(reducing_gerg(&x, &p, &[bad], &mut a, &mut b)),
        "beta_v"
    );
    let bad = LjPair {
        zeta_t: t(f64::NAN),
        ..l[0]
    };
    assert_eq!(name(reducing_lj(&x, &p, &[bad], &mut a, &mut b)), "zeta_t");
    // Given an excess that makes T_r negative, then there is no value.
    let low = LjPair {
        zeta_t: t(-1e6),
        ..l[0]
    };
    let half = [T::HALF, T::HALF];
    assert_eq!(
        name(reducing_lj(&half, &p, &[low], &mut a, &mut b)),
        "other"
    );
}

#[test]
fn bad_inputs_f64() {
    bad_inputs::<f64>();
}
#[test]
fn bad_inputs_f32() {
    bad_inputs::<f32>();
}

// Departure functions. All coefficients, F_ij and states are synthetic (made up); the
// references are mpmath values from `tools/oracle/gen_departure.py`.
const DEPARTURE: &str = include_str!("data/departure.tsv");
const POINTS: [(&str, f64, f64); 2] = [("a", 0.5, 1.25), ("b", 1.25, 0.875)];
const RECORD: &str = include_str!("../docs/expansion/x56-mixtures-and-departure-funct.md");

fn power<T: Float>(v: (f64, u32, f64, u32, f64)) -> PowerTerm<T> {
    PowerTerm {
        n: t(v.0),
        d: v.1,
        t: t(v.2),
        l: v.3,
        gamma: t(v.4),
    }
}

fn bell<T: Float>(n: f64, d: u32, v: [f64; 5]) -> GergTerm<T> {
    GergTerm {
        n: t(n),
        d,
        t: t(v[0]),
        eta: t(v[1]),
        epsilon: t(v[2]),
        beta: t(v[3]),
        gamma: t(v[4]),
    }
}

/// The power and GERG terms of the shared (generalized) and the binary-specific function.
struct Terms<T> {
    power: [Vec<PowerTerm<T>>; 2],
    gerg: [Vec<GergTerm<T>>; 2],
}

impl<T: Float> Terms<T> {
    fn new() -> Self {
        Self {
            power: [
                vec![power((0.5, 1, 0.5, 0, 0.0)), power((-0.25, 2, 1.5, 1, 1.0))],
                vec![power((-0.125, 3, 0.75, 0, 0.0))],
            ],
            gerg: [
                vec![bell(0.375, 2, [1.25, 1.0, 0.5, 0.75, 0.5])],
                vec![
                    bell(0.625, 1, [2.0, 0.5, 0.25, 0.25, 0.75]),
                    bell(-0.5, 3, [1.0, 1.25, 0.5, 0.5, 0.25]),
                ],
            ],
        }
    }

    /// The pairs (0,1), (0,2), (1,2) of `n` components.
    fn pairs(&self, n: usize) -> Vec<DeparturePair<'_, T>> {
        [(0.75, 0), (1.25, 0), (1.0, 1)][..n * (n - 1) / 2]
            .iter()
            .map(|&(f, k)| DeparturePair {
                f: t(f),
                power: &self.power[k],
                gerg: &self.gerg[k],
            })
            .collect()
    }
}

fn compare_departure<T: Float>(function: &str, case: &str, d: Derivs<T>, dx: &[T]) {
    let mut rows = 0;
    for line in DEPARTURE.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != function || f[1] != case {
            continue;
        }
        let i: usize = f[3].parse().unwrap();
        let want: f64 = f[4].parse().unwrap();
        let value = if f[2] == "d" { d.to_array()[i] } else { dx[i] }.to_f64();
        let bound = 64.0 * T::EPSILON.to_f64() * want.abs().max(1.0);
        assert!((value - want).abs() <= bound, "{line}: {value}");
        rows += 1;
    }
    assert_eq!(rows, 6 + dx.len(), "{function} {case}");
}

fn departure_reference<T: Float>() {
    let terms = Terms::<T>::new();
    for (case, fractions) in CASES {
        let x: Vec<T> = fractions.iter().map(|&v| t(v)).collect();
        for (point, delta, tau) in POINTS {
            let mut dx = vec![T::ONE; x.len()];
            let d = departure(&x, &terms.pairs(x.len()), t(delta), t(tau), &mut dx).unwrap();
            compare_departure("departure", &format!("{case}_{point}"), d, &dx);
        }
    }
}

#[test]
fn departure_matches_synthetic_mpmath_f64() {
    departure_reference::<f64>();
}
#[test]
fn departure_matches_synthetic_mpmath_f32() {
    departure_reference::<f32>();
}

fn departure_zero<T: Float>() {
    let terms = Terms::<T>::new();
    let mut pairs = terms.pairs(3);
    let mut dx = [T::ONE; 3];
    // a pure component: the value and the delta and tau derivatives are exactly zero
    for x in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        let x = x.map(t::<T>);
        let d = departure(&x, &pairs, t(0.5), t(1.25), &mut dx).unwrap();
        assert_eq!(d.to_array(), [T::ZERO; 6]);
    }
    for p in &mut pairs {
        p.f = T::ZERO;
    }
    let x = [0.25, 0.375, 0.375].map(t::<T>);
    let d = departure(&x, &pairs, t(0.5), t(1.25), &mut dx).unwrap();
    assert_eq!(d.to_array(), [T::ZERO; 6]);
    assert_eq!(dx, [T::ZERO; 3]);
}

#[test]
fn departure_is_exactly_zero() {
    departure_zero::<f64>();
    departure_zero::<f32>();
}

fn departure_mixture<T: Float>() {
    let terms = Terms::<T>::new();
    let rest = [
        [power((0.5, 1, 0.5, 0, 0.0)), power((-1.25, 2, 1.5, 1, 1.0))],
        [
            power((-0.75, 1, 0.5, 0, 0.0)),
            power((-0.5, 2, 1.5, 1, 1.0)),
        ],
        [
            power((0.25, 1, 0.5, 0, 0.0)),
            power((-1.75, 2, 1.5, 1, 1.0)),
        ],
    ];
    for (case, fractions) in CASES {
        let n = fractions.len();
        let x: Vec<T> = fractions.iter().map(|&v| t(v)).collect();
        let parts: Vec<Component<'_, T>> = (0..n)
            .map(|i| Component {
                critical: pure(3)[i],
                ideal: Ideal {
                    a1: T::ZERO,
                    a2: T::ZERO,
                    c: T::ONE,
                    power: &[],
                    planck: &[],
                },
                residual: Residual {
                    power: &rest[i],
                    gauss: &[],
                    nonanalytic: &[],
                },
            })
            .collect();
        let r = Reducing {
            t_r: t(320.0),
            rho_r: t(5120.0),
        };
        let (delta, tau) = (t(0.5), t(1.25));
        let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let plain = mixture_alpha(&x, &parts, r, delta, tau, &mut a, &mut b).unwrap();
        let (mut da0, mut dar) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let mut pairs = terms.pairs(n);
        let m =
            mixture_alpha_departure(&x, &parts, r, &pairs, delta, tau, &mut da0, &mut dar).unwrap();
        compare_departure("mixture_alpha_departure", case, m.residual, &dar);
        assert_eq!(m.ideal, plain.ideal);
        assert_eq!(da0, a);
        // F_ij = 0: the same results as without departure
        for p in &mut pairs {
            p.f = T::ZERO;
        }
        let m =
            mixture_alpha_departure(&x, &parts, r, &pairs, delta, tau, &mut da0, &mut dar).unwrap();
        assert_eq!(m, plain);
        assert_eq!(dar, b);
    }
}

#[test]
fn mixture_with_departure_matches_synthetic_mpmath_f64() {
    departure_mixture::<f64>();
}
#[test]
fn mixture_with_departure_matches_synthetic_mpmath_f32() {
    departure_mixture::<f32>();
}

#[test]
fn departure_bad_inputs() {
    let terms = Terms::<f64>::new();
    let pairs = terms.pairs(2);
    let x = [0.5, 0.5];
    let mut dx = [0.0; 2];
    let mut short = [0.0; 1];
    let run = |x: &[f64], p: &[DeparturePair<'_, f64>], delta, dx: &mut [f64]| {
        name(departure(x, p, delta, 1.0, dx))
    };
    assert_eq!(run(&[0.5, 0.25], &pairs, 1.0, &mut dx), "x");
    assert_eq!(run(&x, &[], 1.0, &mut dx), "pairs");
    assert_eq!(run(&x, &pairs, 1.0, &mut short), "dx");
    assert_eq!(run(&x, &pairs, -1.0, &mut dx), "delta");
    let bad = DeparturePair {
        f: f64::NAN,
        ..pairs[0]
    };
    assert_eq!(run(&x, &[bad], 1.0, &mut dx), "f");
}

#[test]
fn x56_record_lists_functions_and_marks_synthetic_tests() {
    for text in [
        "mixture::departure(",
        "mixture::mixture_alpha_departure(",
        "departure_matches_synthetic_mpmath",
        "mixture_with_departure_matches_synthetic_mpmath",
        "synthetic",
        "Later work",
    ] {
        assert!(RECORD.contains(text), "{text}");
    }
    assert!(!RECORD.contains("| to build |"));
}
