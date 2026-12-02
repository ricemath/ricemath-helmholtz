//! Double-exponential reference replays and limiting identities.
use ricemath_helmholtz::residual::{DoubleExpTerm, double_exp_terms, power_terms};
use ricemath_helmholtz::{Derivs, Error, Float, PowerTerm};

fn terms<T: Float>() -> [DoubleExpTerm<T>; 2] {
    [
        (0.75, 1, -0.5, 1, 0.5, 1, 0.25),
        (-0.25, 2, 1.25, 2, 0.25, 3, 0.5),
    ]
    .map(|(n, d, t, ld, gd, lt, gt)| DoubleExpTerm {
        n: T::from_f64(n),
        d,
        t: T::from_f64(t),
        ld,
        gd: T::from_f64(gd),
        lt,
        gt: T::from_f64(gt),
    })
}
fn fields<T: Float>(v: Derivs<T>) -> [T; 6] {
    [v.a, v.a_d, v.a_t, v.a_dd, v.a_dt, v.a_tt]
}
fn replay<T: Float>(text: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        assert_eq!(f[0], "double_exp_terms");
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let mut ts = terms::<T>();
        match f[2] {
            "n" => ts[0].n = T::from_f64(f64::NAN),
            "d" => ts[0].d = 0,
            "ld" => ts[0].ld = 65,
            "gd" => ts[0].gd = T::ZERO,
            "lt" => ts[0].lt = 0,
            "gt" => ts[0].gt = T::ZERO,
            "-" => {}
            other => panic!("unknown mutation {other}"),
        }
        let selected = match f[1] {
            "1" => &ts[..1],
            "2" => &ts[1..],
            "3" => &ts[..],
            _ => panic!("bad set"),
        };
        let result = double_exp_terms(selected, T::from_f64(n(3)), T::from_f64(n(4)));
        if f[7] == "-" {
            let out = f[6].parse::<usize>().unwrap();
            let got = fields(result.unwrap())[out].to_f64();
            assert!(
                (got - n(8)).abs() <= n(10) * T::EPSILON.to_f64() * n(9),
                "{line}: {got}"
            );
            assert!((n(11) - n(8)).abs() <= 1e-9 * n(9), "route X: {line}");
            values += 1;
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[7], format!("InvalidInput:{name}"))
                }
                other => panic!("{line}: {other:?}"),
            }
            errors += 1;
        }
    }
    assert_eq!((values, errors), (72, 6));
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/double_exp.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/double_exp_f32.tsv"));
}

#[test]
fn limiting_power_sum_and_empty() {
    for (delta, tau) in [(0.0, 1.0), (0.3, 0.4), (1.0, 1.0), (2.2, 2.5)] {
        let mut ts = terms::<f64>();
        let sum = fields(double_exp_terms(&ts, delta, tau).unwrap());
        let a = fields(double_exp_terms(&ts[..1], delta, tau).unwrap());
        let b = fields(double_exp_terms(&ts[1..], delta, tau).unwrap());
        for ((v, x), y) in sum.into_iter().zip(a).zip(b) {
            assert!((v - (x + y)).abs() <= 4.0 * f64::EPSILON * (v.abs() + x.abs() + y.abs()));
        }
        ts[0].gt = 1e-300;
        let t = ts[0];
        let p = PowerTerm {
            n: t.n,
            d: t.d,
            t: t.t,
            l: t.ld,
            gamma: t.gd,
        };
        for (x, y) in fields(double_exp_terms(&ts[..1], delta, tau).unwrap())
            .into_iter()
            .zip(fields(power_terms(&[p], delta, tau).unwrap()))
        {
            assert!((x - y).abs() <= 8.0 * f64::EPSILON * (x.abs() + y.abs()));
        }
        assert_eq!(
            double_exp_terms::<f64>(&[], delta, tau).unwrap(),
            Derivs::zero()
        );
        assert_eq!(
            double_exp_terms::<f32>(
                &[],
                <f32 as Float>::from_f64(delta),
                <f32 as Float>::from_f64(tau)
            )
            .unwrap(),
            Derivs::zero()
        );
    }
}

#[test]
fn input_boundaries_and_nonfinite_results() {
    let good = terms::<f64>()[0];
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (term, field) in [
            (DoubleExpTerm { n: bad, ..good }, "n"),
            (DoubleExpTerm { t: bad, ..good }, "t"),
            (DoubleExpTerm { gd: bad, ..good }, "gd"),
            (DoubleExpTerm { gt: bad, ..good }, "gt"),
        ] {
            assert!(
                matches!(double_exp_terms(&[term], 1.0, 1.0), Err(Error::InvalidInput { name, .. }) if name == field)
            );
        }
    }
    for (term, field) in [
        (DoubleExpTerm { d: 65, ..good }, "d"),
        (DoubleExpTerm { ld: 0, ..good }, "ld"),
        (DoubleExpTerm { gd: -1.0, ..good }, "gd"),
        (DoubleExpTerm { gt: -1.0, ..good }, "gt"),
    ] {
        assert!(
            matches!(double_exp_terms(&[term], -1.0, 0.0), Err(Error::InvalidInput { name, .. }) if name == field)
        );
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            double_exp_terms(&[good], bad, 1.0),
            Err(Error::InvalidInput { name: "delta", .. })
        ));
        assert!(matches!(
            double_exp_terms(&[good], 1.0, bad),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
    }
    assert!(matches!(
        double_exp_terms::<f64>(&[], 1.0, 0.0),
        Err(Error::InvalidInput { name: "tau", .. })
    ));
    let boundary = DoubleExpTerm {
        d: 64,
        ld: 64,
        lt: 65,
        ..good
    };
    assert!(double_exp_terms(&[boundary], 0.0, 1.0).is_ok());
    let huge = DoubleExpTerm {
        n: f64::MAX,
        ..good
    };
    assert!(matches!(
        double_exp_terms(&[huge; 4], 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
