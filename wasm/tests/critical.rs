//! The wasm call list of the `critical` functions gives the same bits as the Rust core.
#[cfg(test)]
mod tests {
    use ricemath_helmholtz::critical::{
        critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal,
    };
    use ricemath_helmholtz::{
        AncillaryTerm, Error, Float, Fluid, Ideal, PlanckEinstein, PowerTerm, Residual,
    };
    use ricemath_helmholtz_wasm::{FUNCTION_NAMES, Fault, call};

    const HEAD: [f64; 8] = [
        400.0,
        5000.0,
        8.314_462_618,
        0.05,
        404.453_3,
        5_036_424.5,
        5178.604,
        30000.0,
    ];
    const IDEAL: [f64; 9] = [-3.0, 4.5, 2.5, 0.0, 2.0, 1.2, 1.8, 0.6, 4.7];
    const POWER: [[f64; 5]; 8] = [
        [0.35, 1.0, 0.25, 0.0, 0.0],
        [-1.73, 1.0, 1.5, 0.0, 0.0],
        [0.48, 2.0, 1.0, 0.0, 0.0],
        [-0.0993, 3.0, 0.0, 0.0, 0.0],
        [0.001, 8.0, 0.0, 0.0, 0.0],
        [-0.04, 2.0, 2.0, 1.0, 1.0],
        [0.015, 3.0, 3.0, 2.0, 1.0],
        [-0.002, 1.0, 4.0, 3.0, 1.3],
    ];
    const LIQUID: [f64; 2] = [1.2, 0.35];
    const VAPOR: [f64; 2] = [-6.0, 0.4];

    fn flat_fluid() -> Vec<f64> {
        let mut a = HEAD.to_vec();
        a.extend(IDEAL);
        a.extend([8.0, 0.0, 0.0]);
        a.extend(POWER.iter().flatten());
        a
    }

    fn whole(x: f64) -> u32 {
        format!("{x:.0}").parse().unwrap()
    }

    fn run<T: Float>(name: &str, tail: &[f64]) -> Result<Vec<f64>, Fault> {
        let k = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .unwrap();
        let mut a = flat_fluid();
        a.extend(tail);
        let mut out = Vec::new();
        call::<T>(u32::try_from(k).unwrap(), &a, &mut out).map(|()| out)
    }

    fn same(got: &[f64], want: &[f64]) {
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(got), bits(want), "{got:?} {want:?}");
    }

    type Parts<T> = ([PlanckEinstein<T>; 2], [PowerTerm<T>; 8]);

    fn parts<T: Float>() -> Parts<T> {
        let f = T::from_f64;
        let planck = [(1.2, 1.8), (0.6, 4.7)].map(|(v, theta)| PlanckEinstein {
            v: f(v),
            theta: f(theta),
        });
        let power = POWER.map(|p| PowerTerm {
            n: f(p[0]),
            d: whole(p[1]),
            t: f(p[2]),
            l: whole(p[3]),
            gamma: f(p[4]),
        });
        (planck, power)
    }

    fn core_fluid<T: Float>((planck, power): &Parts<T>) -> Fluid<'_, T> {
        let f = T::from_f64;
        Fluid {
            t_red: f(HEAD[0]),
            rho_red: f(HEAD[1]),
            r: f(HEAD[2]),
            molar_mass: f(HEAD[3]),
            t_crit: f(HEAD[4]),
            p_crit: f(HEAD[5]),
            rho_crit: f(HEAD[6]),
            rho_max: f(HEAD[7]),
            ideal: Ideal {
                a1: f(-3.0),
                a2: f(4.5),
                c: f(2.5),
                power: &[],
                planck,
            },
            residual: Residual {
                power,
                gauss: &[],
                nonanalytic: &[],
            },
        }
    }

    fn agree<T: Float>() {
        let f = T::from_f64;
        let parts = parts::<T>();
        let fluid = core_fluid(&parts);
        let fit = |p: [f64; 2]| {
            [AncillaryTerm {
                n: f(p[0]),
                t: f(p[1]),
            }]
        };

        let c = critical_point(&fluid, f(400.0), f(5000.0)).unwrap();
        let got = run::<T>("critical_point", &[400.0, 5000.0]).unwrap();
        same(
            &got,
            &[
                c.t.to_f64(),
                c.rho.to_f64(),
                c.p.to_f64(),
                f64::from(c.iterations),
            ],
        );

        let t = 242.671_981_811_523_44;
        let s = saturation_t_from_spinodal(&fluid, f(t)).unwrap();
        let want = [
            s.p.to_f64(),
            s.rho_l.to_f64(),
            s.rho_v.to_f64(),
            f64::from(s.iterations),
        ];
        same(
            &run::<T>("saturation_t_from_spinodal", &[t]).unwrap(),
            &want,
        );

        let s = saturation_t_from_ancillary(&fluid, &fit(LIQUID), &fit(VAPOR), f(t)).unwrap();
        let want = [
            s.p.to_f64(),
            s.rho_l.to_f64(),
            s.rho_v.to_f64(),
            f64::from(s.iterations),
        ];
        let mut tail = vec![t, 1.0];
        tail.extend(LIQUID);
        tail.extend(VAPOR);
        same(
            &run::<T>("saturation_t_from_ancillary", &tail).unwrap(),
            &want,
        );

        assert!(matches!(
            run::<T>("saturation_t_from_spinodal", &[-1.0]),
            Err(Fault::Core(Error::InvalidInput { name: "t", .. }))
        ));
        assert!(matches!(
            run::<T>("critical_point", &[400.0]),
            Err(Fault::BadCall(_))
        ));
    }

    #[test]
    fn given_the_call_list_when_run_in_f64_then_results_equal_the_core() {
        agree::<f64>();
    }

    #[test]
    fn given_the_call_list_when_run_in_f32_then_results_equal_the_core() {
        agree::<f32>();
    }
}
