//! The C functions of the `critical` module give the same bits as the Rust core.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_helmholtz::critical::{
        critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal,
    };
    use ricemath_helmholtz::{
        AncillaryTerm, Float, Fluid, Ideal, PlanckEinstein, PowerTerm, Residual,
    };
    use ricemath_helmholtz_capi::*;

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

    fn whole(x: f64) -> u32 {
        format!("{x:.0}").parse().unwrap()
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

    fn c_fluid<T: Float>(
        fluid: &Fluid<'_, T>,
        c_planck: &[RmHelmholtzPlanckEinstein<T>],
        c_power: &[RmHelmholtzPowerTerm<T>],
    ) -> RmHelmholtzFluid<T> {
        RmHelmholtzFluid {
            t_red: fluid.t_red,
            rho_red: fluid.rho_red,
            r: fluid.r,
            molar_mass: fluid.molar_mass,
            t_crit: fluid.t_crit,
            p_crit: fluid.p_crit,
            rho_crit: fluid.rho_crit,
            rho_max: fluid.rho_max,
            ideal: RmHelmholtzIdeal {
                a1: fluid.ideal.a1,
                a2: fluid.ideal.a2,
                c: fluid.ideal.c,
                power: ptr::null(),
                power_len: 0,
                planck: c_planck.as_ptr(),
                planck_len: c_planck.len(),
            },
            residual: RmHelmholtzResidual {
                power: c_power.as_ptr(),
                power_len: c_power.len(),
                gauss: ptr::null(),
                gauss_len: 0,
                nonanalytic: ptr::null(),
                nonanalytic_len: 0,
            },
        }
    }

    fn bits<T: Float>(v: [T; 3], n: u32) -> ([u64; 3], u32) {
        (v.map(|x| x.to_f64().to_bits()), n)
    }

    const T_SAT: f64 = 242.671_981_811_523_44;

    macro_rules! precision {
        ($module:ident, $t:ty, $critical:ident, $spinodal:ident, $ancillary:ident) => {
            mod $module {
                use super::*;

                fn with_fluid(check: impl FnOnce(&Fluid<'_, $t>, &RmHelmholtzFluid<$t>)) {
                    let parts = parts::<$t>();
                    let c_planck = parts.0.map(|p| RmHelmholtzPlanckEinstein {
                        v: p.v,
                        theta: p.theta,
                    });
                    let c_power = parts.1.map(|p| RmHelmholtzPowerTerm {
                        n: p.n,
                        d: p.d,
                        t: p.t,
                        l: p.l,
                        gamma: p.gamma,
                    });
                    let fluid = core_fluid(&parts);
                    check(&fluid, &c_fluid(&fluid, &c_planck, &c_power));
                }

                fn empty() -> RmHelmholtzSaturation<$t> {
                    RmHelmholtzSaturation {
                        p: 0.0,
                        rho_l: 0.0,
                        rho_v: 0.0,
                        iterations: 0,
                    }
                }

                #[test]
                fn given_a_start_when_critical_point_runs_then_it_equals_the_core() {
                    with_fluid(|fluid, c| {
                        let want = critical_point(fluid, 400.0, 5000.0).unwrap();
                        let mut got = RmHelmholtzCriticalPointValues {
                            t: 0.0,
                            rho: 0.0,
                            p: 0.0,
                            iterations: 0,
                        };
                        let status =
                            // SAFETY: the pointers are live, aligned and disjoint; detail is null.
                            unsafe { $critical(c, 400.0, 5000.0, &raw mut got, ptr::null_mut()) };
                        assert_eq!(status, 0);
                        assert_eq!(
                            bits([got.t, got.rho, got.p], got.iterations),
                            bits([want.t, want.rho, want.p], want.iterations)
                        );
                    });
                }

                #[test]
                fn given_no_start_when_the_spinodal_solve_runs_then_it_equals_the_core() {
                    with_fluid(|fluid, c| {
                        let t = <$t as Float>::from_f64(T_SAT);
                        let want = saturation_t_from_spinodal(fluid, t).unwrap();
                        let mut got = empty();
                        // SAFETY: as above.
                        let status = unsafe { $spinodal(c, t, &raw mut got, ptr::null_mut()) };
                        assert_eq!(status, 0);
                        assert_eq!(
                            bits([got.p, got.rho_l, got.rho_v], got.iterations),
                            bits([want.p, want.rho_l, want.rho_v], want.iterations)
                        );
                    });
                }

                #[test]
                fn given_fits_when_the_ancillary_solve_runs_then_it_equals_the_core() {
                    with_fluid(|fluid, c| {
                        let f = <$t as Float>::from_f64;
                        let fit = |p: [f64; 2]| AncillaryTerm {
                            n: f(p[0]),
                            t: f(p[1]),
                        };
                        let (liquid, vapor) = ([fit(LIQUID)], [fit(VAPOR)]);
                        let c_liquid = liquid.map(|a| RmHelmholtzAncillaryTerm { n: a.n, t: a.t });
                        let c_vapor = vapor.map(|a| RmHelmholtzAncillaryTerm { n: a.n, t: a.t });
                        let want =
                            saturation_t_from_ancillary(fluid, &liquid, &vapor, f(T_SAT)).unwrap();
                        let mut got = empty();
                        // SAFETY: as above; each array is readable for its length.
                        let status = unsafe {
                            $ancillary(
                                c,
                                c_liquid.as_ptr(),
                                1,
                                c_vapor.as_ptr(),
                                1,
                                f(T_SAT),
                                &raw mut got,
                                ptr::null_mut(),
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(
                            bits([got.p, got.rho_l, got.rho_v], got.iterations),
                            bits([want.p, want.rho_l, want.rho_v], want.iterations)
                        );
                    });
                }

                #[test]
                fn given_a_bad_input_when_a_solve_runs_then_output_is_unchanged() {
                    with_fluid(|_, c| {
                        let mut got = empty();
                        // SAFETY: as above.
                        let status = unsafe { $spinodal(c, -1.0, &raw mut got, ptr::null_mut()) };
                        assert_eq!(status, 1 + 256 * 2);
                        let status =
                            // SAFETY: the null fluid is rejected before use.
                            unsafe { $spinodal(ptr::null(), 300.0, &raw mut got, ptr::null_mut()) };
                        assert_eq!(status, 4 + 256);
                        assert_eq!(got, empty());
                    });
                }
            }
        };
    }

    precision!(
        double,
        f64,
        rm_helmholtz_critical_point,
        rm_helmholtz_saturation_t_from_spinodal,
        rm_helmholtz_saturation_t_from_ancillary
    );
    precision!(
        single,
        f32,
        rm_helmholtz_critical_point_f32,
        rm_helmholtz_saturation_t_from_spinodal_f32,
        rm_helmholtz_saturation_t_from_ancillary_f32
    );
}
