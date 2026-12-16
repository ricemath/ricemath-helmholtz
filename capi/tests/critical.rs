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

    #[test]
    fn given_f64_inputs_when_the_c_functions_run_then_results_equal_the_core() {
        type T = f64;
        let f = <T as Float>::from_f64;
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
        let fluid = Fluid {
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
                planck: &planck,
            },
            residual: Residual {
                power: &power,
                gauss: &[],
                nonanalytic: &[],
            },
        };
        let fit = |p: [f64; 2]| {
            [AncillaryTerm {
                n: f(p[0]),
                t: f(p[1]),
            }]
        };

        let c_planck = planck.map(|p| RmHelmholtzPlanckEinstein {
            v: p.v,
            theta: p.theta,
        });
        let c_power = power.map(|p| RmHelmholtzPowerTerm {
            n: p.n,
            d: p.d,
            t: p.t,
            l: p.l,
            gamma: p.gamma,
        });
        let c_fluid = RmHelmholtzFluid {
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
        };
        let liquid = fit(LIQUID);
        let vapor = fit(VAPOR);
        let c_liquid = [RmHelmholtzAncillaryTerm {
            n: liquid[0].n,
            t: liquid[0].t,
        }];
        let c_vapor = [RmHelmholtzAncillaryTerm {
            n: vapor[0].n,
            t: vapor[0].t,
        }];
        let t = f(242.671_981_811_523_44);

        let want = critical_point(&fluid, f(400.0), f(5000.0)).unwrap();
        let mut got = RmHelmholtzCriticalPointValues {
            t: 0.0,
            rho: 0.0,
            p: 0.0,
            iterations: 0,
        };
        // SAFETY: every pointer is live, aligned and disjoint; detail may be null.
        let status = unsafe {
            rm_helmholtz_critical_point(
                &raw const c_fluid,
                f(400.0),
                f(5000.0),
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            (
                got.t.to_bits(),
                got.rho.to_bits(),
                got.p.to_bits(),
                got.iterations
            ),
            (
                want.t.to_bits(),
                want.rho.to_bits(),
                want.p.to_bits(),
                want.iterations
            )
        );

        let empty = RmHelmholtzSaturation {
            p: 0.0,
            rho_l: 0.0,
            rho_v: 0.0,
            iterations: 0,
        };
        let bits = |p: T, l: T, v: T, n: u32| (p.to_bits(), l.to_bits(), v.to_bits(), n);
        let want = saturation_t_from_spinodal(&fluid, t).unwrap();
        let mut got = empty;
        // SAFETY: as above.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal(
                &raw const c_fluid,
                t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            bits(got.p, got.rho_l, got.rho_v, got.iterations),
            bits(want.p, want.rho_l, want.rho_v, want.iterations)
        );

        let want = saturation_t_from_ancillary(&fluid, &liquid, &vapor, t).unwrap();
        let mut got = empty;
        // SAFETY: as above; each array is readable for its length.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_ancillary(
                &raw const c_fluid,
                c_liquid.as_ptr(),
                1,
                c_vapor.as_ptr(),
                1,
                t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            bits(got.p, got.rho_l, got.rho_v, got.iterations),
            bits(want.p, want.rho_l, want.rho_v, want.iterations)
        );

        // Invalid temperature (position 1) and a null fluid: the output does not change.
        let mut got = empty;
        // SAFETY: as above.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal(
                &raw const c_fluid,
                -t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 1 + 256 * 2);
        // SAFETY: the null fluid is rejected before use.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal(ptr::null(), t, &raw mut got, ptr::null_mut())
        };
        assert_eq!(status, 4 + 256);
        assert_eq!(got, empty);
    }

    #[test]
    fn given_f32_inputs_when_the_c_functions_run_then_results_equal_the_core() {
        type T = f32;
        let f = <T as Float>::from_f64;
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
        let fluid = Fluid {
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
                planck: &planck,
            },
            residual: Residual {
                power: &power,
                gauss: &[],
                nonanalytic: &[],
            },
        };
        let fit = |p: [f64; 2]| {
            [AncillaryTerm {
                n: f(p[0]),
                t: f(p[1]),
            }]
        };

        let c_planck = planck.map(|p| RmHelmholtzPlanckEinstein {
            v: p.v,
            theta: p.theta,
        });
        let c_power = power.map(|p| RmHelmholtzPowerTerm {
            n: p.n,
            d: p.d,
            t: p.t,
            l: p.l,
            gamma: p.gamma,
        });
        let c_fluid = RmHelmholtzFluid {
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
        };
        let liquid = fit(LIQUID);
        let vapor = fit(VAPOR);
        let c_liquid = [RmHelmholtzAncillaryTerm {
            n: liquid[0].n,
            t: liquid[0].t,
        }];
        let c_vapor = [RmHelmholtzAncillaryTerm {
            n: vapor[0].n,
            t: vapor[0].t,
        }];
        let t = f(242.671_981_811_523_44);

        let want = critical_point(&fluid, f(400.0), f(5000.0)).unwrap();
        let mut got = RmHelmholtzCriticalPointValues {
            t: 0.0,
            rho: 0.0,
            p: 0.0,
            iterations: 0,
        };
        // SAFETY: every pointer is live, aligned and disjoint; detail may be null.
        let status = unsafe {
            rm_helmholtz_critical_point_f32(
                &raw const c_fluid,
                f(400.0),
                f(5000.0),
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            (
                got.t.to_bits(),
                got.rho.to_bits(),
                got.p.to_bits(),
                got.iterations
            ),
            (
                want.t.to_bits(),
                want.rho.to_bits(),
                want.p.to_bits(),
                want.iterations
            )
        );

        let empty = RmHelmholtzSaturation {
            p: 0.0,
            rho_l: 0.0,
            rho_v: 0.0,
            iterations: 0,
        };
        let bits = |p: T, l: T, v: T, n: u32| (p.to_bits(), l.to_bits(), v.to_bits(), n);
        let want = saturation_t_from_spinodal(&fluid, t).unwrap();
        let mut got = empty;
        // SAFETY: as above.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal_f32(
                &raw const c_fluid,
                t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            bits(got.p, got.rho_l, got.rho_v, got.iterations),
            bits(want.p, want.rho_l, want.rho_v, want.iterations)
        );

        let want = saturation_t_from_ancillary(&fluid, &liquid, &vapor, t).unwrap();
        let mut got = empty;
        // SAFETY: as above; each array is readable for its length.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_ancillary_f32(
                &raw const c_fluid,
                c_liquid.as_ptr(),
                1,
                c_vapor.as_ptr(),
                1,
                t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(
            bits(got.p, got.rho_l, got.rho_v, got.iterations),
            bits(want.p, want.rho_l, want.rho_v, want.iterations)
        );

        // Invalid temperature (position 1) and a null fluid: the output does not change.
        let mut got = empty;
        // SAFETY: as above.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal_f32(
                &raw const c_fluid,
                -t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 1 + 256 * 2);
        // SAFETY: the null fluid is rejected before use.
        let status = unsafe {
            rm_helmholtz_saturation_t_from_spinodal_f32(
                ptr::null(),
                t,
                &raw mut got,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 4 + 256);
        assert_eq!(got, empty);
    }
}
