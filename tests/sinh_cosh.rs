//! Given generated references, when evaluated, then O bounds and route X agree.
use ricemath_helmholtz::ideal::sinh_cosh_terms;
use ricemath_helmholtz::{Error, Float, PlanckEinstein};

fn terms<T: Float>(code: &str) -> ([PlanckEinstein<T>; 2], [PlanckEinstein<T>; 2]) {
    let (s, c) = if code == "2" {
        ([(0.5, 40.0), (2.0, 0.25)], [(-0.5, 0.01), (1.25, 2.0)])
    } else {
        ([(1.5, 0.01), (-0.25, 2.0)], [(0.75, 0.5), (0.125, 40.0)])
    };
    let convert = |(v, theta)| PlanckEinstein {
        v: T::from_f64(v),
        theta: T::from_f64(theta),
    };
    let (mut s, mut c) = (s.map(convert), c.map(convert));
    match code {
        "3" => s[0].v = T::from_f64(f64::NAN),
        "4" => s[0].theta = T::ZERO,
        "5" => c[0].v = T::from_f64(f64::INFINITY),
        "6" => c[0].theta = -T::ONE,
        "7" => s[0].theta = T::from_f64(40.0),
        _ => {}
    }
    (s, c)
}

fn replay<T: Float>(text: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        assert_eq!(f[0], "sinh_cosh_terms");
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let (s, c) = terms::<T>(f[1]);
        let result = sinh_cosh_terms(&s, &c, T::from_f64(n(3)));
        if f[7] == "-" {
            let d = result.unwrap();
            assert!(d.a_d == T::ZERO && d.a_dd == T::ZERO && d.a_dt == T::ZERO);
            let got = match f[6] {
                "0" => d.a,
                "1" => d.a_t,
                "2" => d.a_tt,
                _ => panic!("{line}"),
            }
            .to_f64();
            assert!(
                (got - n(8)).abs() <= n(10) * T::EPSILON.to_f64() * n(9),
                "{line}: {got}"
            );
            assert!((n(11) - n(8)).abs() <= 1e-9 * n(9), "route X: {line}");
            values += 1;
        } else {
            match result {
                Err(Error::NoValue { .. }) => assert_eq!(f[7], "NoValue"),
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[7], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
            errors += 1;
        }
    }
    assert_eq!((values, errors), (30, 6));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/sinh_cosh.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/sinh_cosh_f32.tsv"));
}

fn properties<T: Float>() {
    // Given empty slices, when evaluated, then every derivative is zero.
    let d = sinh_cosh_terms::<T>(&[], &[], T::ONE).unwrap();
    assert!(
        [d.a, d.a_t, d.a_tt, d.a_d, d.a_dd, d.a_dt]
            .into_iter()
            .all(|x| x == T::ZERO)
    );
    let term = [PlanckEinstein {
        v: T::TWO,
        theta: T::ONE,
    }];
    // Given equal positive terms, when summed, then the value is v ln tanh(x).
    for x in [1e-6, 0.1, 0.3] {
        let x = T::from_f64(x);
        let d = sinh_cosh_terms(&term, &term, x).unwrap();
        let m = (-T::TWO * x).exp_m1();
        let expected = T::TWO * (-m / (T::TWO + m)).ln();
        assert!(d.a < T::ZERO);
        assert!((d.a - expected).abs() <= T::from_f64(32.0) * T::EPSILON * expected.abs());
    }
    // Given x=800, when evaluated separately, then values stay finite and curvature vanishes.
    for (s, c) in [(&term[..], &[][..]), (&[][..], &term[..])] {
        let d = sinh_cosh_terms(s, c, T::from_f64(800.0)).unwrap();
        assert!(d.a.is_finite() && d.a_t.is_finite() && d.a_tt.abs() <= T::EPSILON);
    }
    for tau in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            sinh_cosh_terms::<T>(&[], &[], T::from_f64(tau)),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
    }
}
#[test]
fn identities_limits_and_inputs() {
    properties::<f64>();
    properties::<f32>();
}
