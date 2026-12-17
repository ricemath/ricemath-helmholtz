//! The wasm functions of the `mixture` module give the same bits as the Rust core. Made-up data.
#[cfg(test)]
mod tests {
    use ricemath_helmholtz::gerg::GergTerm;
    use ricemath_helmholtz::mixture::*;
    use ricemath_helmholtz::{Derivs, Float, Ideal, PowerTerm, Residual};
    use ricemath_helmholtz_wasm::{FUNCTION_NAMES, Fault, call};

    const PURE: [f64; 4] = [200.0, 8000.0, 300.0, 5000.0];
    const X: [f64; 2] = [0.25, 0.75];
    // critical point; ideal a1 a2 c and two counts; three residual counts and one power term
    const COMPONENT_TAIL: [f64; 13] = [
        1.0, -2.0, 2.5, 0.0, 0.0, 1.0, 0.0, 0.0, -0.5, 1.0, 1.25, 0.0, 0.0,
    ];
    const PAIR: [f64; 15] = [
        0.75, 1.0, 1.0, -0.5, 1.0, 1.25, 0.0, 0.0, 0.25, 2.0, 0.5, 1.0, 0.5, 0.5, 0.5,
    ];

    fn number(name: &str) -> u32 {
        let k = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes());
        u32::try_from(k.unwrap()).unwrap()
    }
    fn run<T: Float>(name: &str, args: &[&[f64]]) -> Vec<u64> {
        let mut out = Vec::new();
        call::<T>(number(name), &args.concat(), &mut out).unwrap();
        out.iter().map(|v| v.to_bits()).collect()
    }
    fn bits<T: Float>(v: &[&[T]]) -> Vec<u64> {
        v.concat().iter().map(|x| x.to_f64().to_bits()).collect()
    }
    fn six<T: Float>(d: Derivs<T>) -> [T; 6] {
        d.to_array()
    }

    fn reducing<T: Float>() {
        let t = T::from_f64;
        let x = X.map(t);
        let pure = [(200.0, 8000.0), (300.0, 5000.0)].map(|(a, b)| PureCritical {
            t_c: t(a),
            rho_c: t(b),
        });
        let counted_x: &[f64] = &[2.0, X[0], X[1]];
        let head: &[f64] = &[2.0, PURE[0], PURE[1], PURE[2], PURE[3]];
        let (mut a, mut b) = ([t(0.0); 2], [t(0.0); 2]);

        let g = [GergPair {
            beta_t: t(1.25),
            gamma_t: t(0.875),
            beta_v: t(0.75),
            gamma_v: t(1.125),
        }];
        let r = reducing_gerg(&x, &pure, &g, &mut a, &mut b).unwrap();
        let got = run::<T>(
            "reducing_gerg",
            &[counted_x, head, &[1.0, 1.25, 0.875, 0.75, 1.125]],
        );
        assert_eq!(got, bits(&[&[r.t_r, r.rho_r], &a, &b]));
        let l = [LjPair {
            zeta_t: t(-12.5),
            zeta_v: t(0.000_015),
        }];
        let r = reducing_lj(&x, &pure, &l, &mut a, &mut b).unwrap();
        let got = run::<T>("reducing_lj", &[counted_x, head, &[1.0, -12.5, 0.000_015]]);
        assert_eq!(got, bits(&[&[r.t_r, r.rho_r], &a, &b]));
    }

    fn energies<T: Float>() {
        let t = T::from_f64;
        let x = X.map(t);
        let pure = [(200.0, 8000.0), (300.0, 5000.0)].map(|(a, b)| PureCritical {
            t_c: t(a),
            rho_c: t(b),
        });
        let counted_x: &[f64] = &[2.0, X[0], X[1]];
        let head: &[f64] = &[2.0, PURE[0], PURE[1], PURE[2], PURE[3]];
        let (mut a, mut b) = ([t(0.0); 2], [t(0.0); 2]);

        let power = [PowerTerm {
            n: t(-0.5),
            d: 1,
            t: t(1.25),
            l: 0,
            gamma: t(0.0),
        }];
        let gerg = [GergTerm {
            n: t(0.25),
            d: 2,
            t: t(0.5),
            eta: t(1.0),
            epsilon: t(0.5),
            beta: t(0.5),
            gamma: t(0.5),
        }];
        let pairs = [DeparturePair {
            f: t(0.75),
            power: &power,
            gerg: &gerg,
        }];
        let components = pure.map(|critical| Component {
            critical,
            ideal: Ideal {
                a1: t(1.0),
                a2: t(-2.0),
                c: t(2.5),
                power: &[],
                planck: &[],
            },
            residual: Residual {
                power: &power,
                gauss: &[],
                nonanalytic: &[],
            },
        });
        let first: &[f64] = &[2.0, PURE[0], PURE[1]];
        let tail: &[f64] = &COMPONENT_TAIL;
        let comps = [first, tail, &PURE[2..], tail, &[275.0, 5500.0]].concat();
        let pair: &[f64] = &[&[1.0][..], &PAIR].concat();
        let point: &[f64] = &[0.5, 1.25];
        let (delta, tau) = (t(0.5), t(1.25));

        let d = departure(&x, &pairs, delta, tau, &mut a).unwrap();
        let got = run::<T>("departure", &[counted_x, pair, point]);
        assert_eq!(got, bits(&[&six(d), &a]));
        let reducing = Reducing {
            t_r: t(275.0),
            rho_r: t(5500.0),
        };
        let m = mixture_alpha(&x, &components, reducing, delta, tau, &mut a, &mut b).unwrap();
        let got = run::<T>("mixture_alpha", &[counted_x, &comps, point]);
        assert_eq!(got, bits(&[&six(m.ideal), &six(m.residual), &a, &b]));
        let m = mixture_alpha_departure(
            &x,
            &components,
            reducing,
            &pairs,
            delta,
            tau,
            &mut a,
            &mut b,
        )
        .unwrap();
        let got = run::<T>("mixture_alpha_departure", &[counted_x, &comps, pair, point]);
        assert_eq!(got, bits(&[&six(m.ideal), &six(m.residual), &a, &b]));
    }

    #[test]
    fn every_mixture_function_gives_the_core_bits_f64() {
        reducing::<f64>();
        energies::<f64>();
    }
    #[test]
    fn every_mixture_function_gives_the_core_bits_f32() {
        reducing::<f32>();
        energies::<f32>();
    }
    #[test]
    fn mixture_errors_give_no_result() {
        let mut out = vec![1.0];
        let k = number("departure");
        // fractions that do not sum to 1, then a list that ends too early
        let r = call::<f64>(k, &[1.0, 0.5, 0.0, 0.5, 1.25], &mut out);
        assert!(matches!(r, Err(Fault::Core(_))));
        assert_eq!(out, [0.0; 0]);
        let r = call::<f64>(k, &[1.0, 1.0, 0.0, 0.5], &mut out);
        assert!(matches!(r, Err(Fault::BadCall(_))));
    }
}
