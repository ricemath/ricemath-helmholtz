//! The C functions of the `mixture` module give the same bits as the Rust core. Made-up data.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_helmholtz_capi::*;

    macro_rules! precision {
        ($module:ident, $t:ty, $reducing_gerg:ident, $reducing_lj:ident, $alpha:ident, $departure:ident, $alpha_departure:ident) => {
            mod $module {
                use super::*;
                use ricemath_helmholtz::gerg::GergTerm;
                use ricemath_helmholtz::mixture::*;
                use ricemath_helmholtz::{Derivs, Ideal, PowerTerm, Residual};

                const X: [$t; 2] = [0.25, 0.75];
                const PURE: [(f32, f32); 2] = [(200.0, 8000.0), (300.0, 5000.0)];

                fn pure() -> [PureCritical<$t>; 2] {
                    PURE.map(|(a, b)| PureCritical {
                        t_c: a.into(),
                        rho_c: b.into(),
                    })
                }
                fn c_pure() -> [RmHelmholtzPureCritical<$t>; 2] {
                    pure().map(|p| RmHelmholtzPureCritical {
                        t_c: p.t_c,
                        rho_c: p.rho_c,
                    })
                }
                fn bits(v: &[$t]) -> Vec<u64> {
                    v.iter().map(|&x| f64::from(x).to_bits()).collect()
                }
                fn six(d: Derivs<$t>) -> [$t; 6] {
                    [d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt]
                }
                fn c_six(d: RmHelmholtzDerivs<$t>) -> [$t; 6] {
                    [d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt]
                }

                #[test]
                fn reducing_functions_give_the_core_bits() {
                    let (mut dt, mut dv) = ([0.0; 2], [0.0; 2]);
                    let mut out = RmHelmholtzReducing {
                        t_r: 0.0,
                        rho_r: 0.0,
                    };
                    let (mut want_dt, mut want_dv) = ([0.0; 2], [0.0; 2]);
                    let g = [RmHelmholtzGergPair {
                        beta_t: 1.25,
                        gamma_t: 0.875,
                        beta_v: 0.75,
                        gamma_v: 1.125,
                    }];
                    // SAFETY: every pointer is valid for its stated length or is a tested null.
                    let code = unsafe {
                        $reducing_gerg(
                            X.as_ptr(),
                            c_pure().as_ptr(),
                            2,
                            g.as_ptr(),
                            1,
                            dt.as_mut_ptr(),
                            dv.as_mut_ptr(),
                            &mut out,
                            ptr::null_mut(),
                        )
                    };
                    let core = [GergPair {
                        beta_t: 1.25,
                        gamma_t: 0.875,
                        beta_v: 0.75,
                        gamma_v: 1.125,
                    }];
                    let want =
                        reducing_gerg(&X, &pure(), &core, &mut want_dt, &mut want_dv).unwrap();
                    assert_eq!(code, 0);
                    assert_eq!(bits(&[out.t_r, out.rho_r]), bits(&[want.t_r, want.rho_r]));
                    assert_eq!((bits(&dt), bits(&dv)), (bits(&want_dt), bits(&want_dv)));
                    let l = [RmHelmholtzLjPair {
                        zeta_t: -12.5,
                        zeta_v: 0.000_015,
                    }];
                    // SAFETY: every pointer is valid for its stated length or is a tested null.
                    let code = unsafe {
                        $reducing_lj(
                            X.as_ptr(),
                            c_pure().as_ptr(),
                            2,
                            l.as_ptr(),
                            1,
                            dt.as_mut_ptr(),
                            dv.as_mut_ptr(),
                            &mut out,
                            ptr::null_mut(),
                        )
                    };
                    let core = [LjPair {
                        zeta_t: -12.5,
                        zeta_v: 0.000_015,
                    }];
                    let want = reducing_lj(&X, &pure(), &core, &mut want_dt, &mut want_dv).unwrap();
                    assert_eq!(code, 0);
                    assert_eq!(bits(&[out.t_r, out.rho_r]), bits(&[want.t_r, want.rho_r]));
                    assert_eq!((bits(&dt), bits(&dv)), (bits(&want_dt), bits(&want_dv)));
                }

                #[test]
                fn mixture_and_departure_give_the_core_bits() {
                    let power = [PowerTerm {
                        n: -0.5,
                        d: 1,
                        t: 1.25,
                        l: 0,
                        gamma: 0.0,
                    }];
                    let gerg = [GergTerm {
                        n: 0.25,
                        d: 2,
                        t: 0.5,
                        eta: 1.0,
                        epsilon: 0.5,
                        beta: 0.5,
                        gamma: 0.5,
                    }];
                    let c_power = [RmHelmholtzPowerTerm {
                        n: -0.5,
                        d: 1,
                        t: 1.25,
                        l: 0,
                        gamma: 0.0,
                    }];
                    let c_gerg = [RmHelmholtzGergTerm {
                        n: 0.25,
                        d: 2,
                        t: 0.5,
                        eta: 1.0,
                        epsilon: 0.5,
                        beta: 0.5,
                        gamma: 0.5,
                    }];
                    let pairs = [DeparturePair {
                        f: 0.75,
                        power: &power,
                        gerg: &gerg,
                    }];
                    let c_pairs = [RmHelmholtzDeparturePair {
                        f: 0.75,
                        power: c_power.as_ptr(),
                        power_len: 1,
                        gerg: c_gerg.as_ptr(),
                        gerg_len: 1,
                    }];
                    let components = pure().map(|critical| Component {
                        critical,
                        ideal: Ideal {
                            a1: 1.0,
                            a2: -2.0,
                            c: 2.5,
                            power: &[],
                            planck: &[],
                        },
                        residual: Residual {
                            power: &power,
                            gauss: &[],
                            nonanalytic: &[],
                        },
                    });
                    let c_components = c_pure().map(|critical| RmHelmholtzComponent {
                        critical,
                        ideal: RmHelmholtzIdeal {
                            a1: 1.0,
                            a2: -2.0,
                            c: 2.5,
                            power: ptr::null(),
                            power_len: 0,
                            planck: ptr::null(),
                            planck_len: 0,
                        },
                        residual: RmHelmholtzResidual {
                            power: c_power.as_ptr(),
                            power_len: 1,
                            gauss: ptr::null(),
                            gauss_len: 0,
                            nonanalytic: ptr::null(),
                            nonanalytic_len: 0,
                        },
                    });
                    let reducing = Reducing {
                        t_r: 275.0,
                        rho_r: 5500.0,
                    };
                    let c_reducing = RmHelmholtzReducing {
                        t_r: 275.0,
                        rho_r: 5500.0,
                    };

                    let (mut dx, mut want_dx) = ([0.0; 2], [0.0; 2]);
                    let zero = RmHelmholtzDerivs {
                        a: 0.0,
                        a_d: 0.0,
                        a_t: 0.0,
                        a_dd: 0.0,
                        a_dt: 0.0,
                        a_tt: 0.0,
                    };
                    let mut d = zero;
                    // SAFETY: every pointer is valid for its stated length or is a tested null.
                    let code = unsafe {
                        $departure(
                            X.as_ptr(),
                            2,
                            c_pairs.as_ptr(),
                            1,
                            0.5,
                            1.25,
                            dx.as_mut_ptr(),
                            &mut d,
                            ptr::null_mut(),
                        )
                    };
                    let want = departure(&X, &pairs, 0.5, 1.25, &mut want_dx).unwrap();
                    assert_eq!(code, 0);
                    assert_eq!(
                        (bits(&c_six(d)), bits(&dx)),
                        (bits(&six(want)), bits(&want_dx))
                    );

                    for with_pairs in [false, true] {
                        let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
                        let (mut want_a, mut want_b) = ([0.0; 2], [0.0; 2]);
                        let mut out = RmHelmholtzMixtureAlpha {
                            ideal: zero,
                            residual: zero,
                        };
                        // SAFETY: every pointer is valid for its stated length or is a tested null.
                        let code = unsafe {
                            if with_pairs {
                                $alpha_departure(
                                    X.as_ptr(),
                                    c_components.as_ptr(),
                                    2,
                                    &c_reducing,
                                    0.5,
                                    1.25,
                                    a.as_mut_ptr(),
                                    b.as_mut_ptr(),
                                    &mut out,
                                    c_pairs.as_ptr(),
                                    1,
                                    ptr::null_mut(),
                                )
                            } else {
                                $alpha(
                                    X.as_ptr(),
                                    c_components.as_ptr(),
                                    2,
                                    &c_reducing,
                                    0.5,
                                    1.25,
                                    a.as_mut_ptr(),
                                    b.as_mut_ptr(),
                                    &mut out,
                                    ptr::null_mut(),
                                )
                            }
                        };
                        let want = if with_pairs {
                            mixture_alpha_departure(
                                &X,
                                &components,
                                reducing,
                                &pairs,
                                0.5,
                                1.25,
                                &mut want_a,
                                &mut want_b,
                            )
                        } else {
                            mixture_alpha(
                                &X,
                                &components,
                                reducing,
                                0.5,
                                1.25,
                                &mut want_a,
                                &mut want_b,
                            )
                        }
                        .unwrap();
                        assert_eq!(code, 0);
                        assert_eq!(bits(&c_six(out.ideal)), bits(&six(want.ideal)));
                        assert_eq!(bits(&c_six(out.residual)), bits(&six(want.residual)));
                        assert_eq!((bits(&a), bits(&b)), (bits(&want_a), bits(&want_b)));
                    }
                }

                #[test]
                fn errors_leave_the_outputs_unchanged() {
                    let mut dx = [7.0; 9];
                    let mut d = RmHelmholtzDerivs {
                        a: 7.0,
                        a_d: 7.0,
                        a_t: 7.0,
                        a_dd: 7.0,
                        a_dt: 7.0,
                        a_tt: 7.0,
                    };
                    let x: [$t; 9] = [0.0; 9];
                    let call = |x: *const $t,
                                n: usize,
                                dx: *mut $t,
                                // SAFETY: every pointer is valid for its stated length or is a tested null.
                                d: &mut RmHelmholtzDerivs<$t>| unsafe {
                        $departure(x, n, ptr::null(), 0, 0.5, 1.25, dx, d, ptr::null_mut())
                    };
                    // too many components, a null array, fractions that do not sum to 1
                    assert_eq!(call(x.as_ptr(), 9, dx.as_mut_ptr(), &mut d), 1 + 256);
                    assert_eq!(call(ptr::null(), 2, dx.as_mut_ptr(), &mut d), 4 + 256);
                    assert_eq!(call(x.as_ptr(), 1, dx.as_mut_ptr(), &mut d), 1 + 256);
                    assert_eq!(call(x.as_ptr(), 1, ptr::null_mut(), &mut d), 4 + 256 * 7);
                    assert_eq!(bits(&dx), bits(&[7.0; 9]));
                    assert_eq!(bits(&c_six(d)), bits(&[7.0; 6]));
                }
            }
        };
    }
    precision!(
        double,
        f64,
        rm_helmholtz_reducing_gerg,
        rm_helmholtz_reducing_lj,
        rm_helmholtz_mixture_alpha,
        rm_helmholtz_departure,
        rm_helmholtz_mixture_alpha_departure
    );
    precision!(
        single,
        f32,
        rm_helmholtz_reducing_gerg_f32,
        rm_helmholtz_reducing_lj_f32,
        rm_helmholtz_mixture_alpha_f32,
        rm_helmholtz_departure_f32,
        rm_helmholtz_mixture_alpha_departure_f32
    );
}
