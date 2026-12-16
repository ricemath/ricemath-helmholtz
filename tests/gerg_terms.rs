//! Given generated references, when evaluated, then O bounds and route X agree.
use ricemath_helmholtz::residual::{GergTerm, gerg_terms};
use ricemath_helmholtz::{Error, Float};

fn term<T: Float>(v: [f64; 6], d: u32) -> GergTerm<T> {
    let [n, t, eta, epsilon, beta, gamma] = v.map(T::from_f64);
    GergTerm {
        n,
        d,
        t,
        eta,
        epsilon,
        beta,
        gamma,
    }
}

/// The made-up sets of `tools/oracle/gen_gerg.py`, by code.
fn terms<T: Float>(code: &str) -> Vec<GergTerm<T>> {
    let one = term([0.75, 0.5, 1.0, 0.5, 0.25, 0.5], 1);
    let two = term([-0.25, 1.75, 0.5, 0.5, 2.0, 0.5], 3);
    match code {
        "1" => vec![one],
        "2" => vec![two],
        _ => vec![one, two],
    }
}

fn replay<T: Float>(text: &str) {
    let mut values = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        assert_eq!(f[0], "gerg_terms");
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let d = gerg_terms(&terms::<T>(f[1]), T::from_f64(n(2)), T::from_f64(n(3))).unwrap();
        let got = [d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt];
        let got = got[f[6].parse::<usize>().unwrap()].to_f64();
        assert!(
            (got - n(8)).abs() <= n(10) * T::EPSILON.to_f64() * n(9),
            "{line}: {got}"
        );
        assert!((n(11) - n(8)).abs() <= 1e-9 * n(9), "route X: {line}");
        values += 1;
    }
    assert_eq!(values, 72);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/gerg_terms.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/gerg_terms_f32.tsv"));
}

fn name<T: Float>(t: GergTerm<T>, delta: f64, tau: f64) -> &'static str {
    match gerg_terms(&[t], T::from_f64(delta), T::from_f64(tau)) {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

fn inputs<T: Float>() {
    // Given an empty slice, when summed, then every derivative is zero.
    let z = gerg_terms::<T>(&[], T::ONE, T::ONE).unwrap();
    assert!(
        [z.a, z.a_d, z.a_t, z.a_dd, z.a_dt, z.a_tt]
            .into_iter()
            .all(|x| x == T::ZERO)
    );
    // Given input outside the range, when evaluated, then InvalidInput names it.
    let good = terms::<T>("1")[0];
    for delta in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name(good, delta, 1.0), "delta");
    }
    for tau in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name(good, 1.0, tau), "tau");
    }
    let bad = T::from_f64(f64::NAN);
    for (t, field) in [
        (GergTerm { n: bad, ..good }, "n"),
        (GergTerm { d: 0, ..good }, "d"),
        (GergTerm { d: 65, ..good }, "d"),
        (GergTerm { t: bad, ..good }, "t"),
        (
            GergTerm {
                eta: -T::ONE,
                ..good
            },
            "eta",
        ),
        (
            GergTerm {
                epsilon: bad,
                ..good
            },
            "epsilon",
        ),
        (
            GergTerm {
                beta: -T::ONE,
                ..good
            },
            "beta",
        ),
        (GergTerm { gamma: bad, ..good }, "gamma"),
    ] {
        assert_eq!(name(t, 1.0, 1.0), field);
    }
    // Given a result beyond the type, when evaluated, then NoValue.
    let huge = GergTerm {
        t: T::from_f64(1e6),
        ..good
    };
    assert!(matches!(
        gerg_terms(&[huge], T::ONE, T::from_f64(10.0)),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn empty_and_invalid_inputs() {
    inputs::<f64>();
    inputs::<f32>();
}
