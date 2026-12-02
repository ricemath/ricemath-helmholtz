#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    macro_rules! precision {
        ($test:ident, $t:ty, $ideal:ident, $res:ident, $power:ident, $gauss:ident, $non:ident) => {
            #[test]
            fn $test() {
                let ip = [RmHelmholtzIdealPower { n: 1.0, t: -1.0 }];
                let pe = [RmHelmholtzPlanckEinstein { v: 1.0, theta: 2.0 }];
                let p = [RmHelmholtzPowerTerm { n: 0.5, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
                let g = [RmHelmholtzGaussTerm { n: 0.1, d: 2, t: 1.0, eta: 1.0, beta: 1.0, gamma: 1.0, epsilon: 1.0 }];
                let n = [RmHelmholtzNonAnalyticTerm { n: -0.01, a: 3.5, b: 0.9, beta: 0.3, big_a: 0.3, big_b: 0.2, big_c: 30.0, big_d: 600.0 }];
                let ideal = RmHelmholtzIdeal { a1: 0.0, a2: 0.0, c: 2.5, power: ip.as_ptr(), power_len: 1, planck: pe.as_ptr(), planck_len: 1 };
                let res = RmHelmholtzResidual { power: p.as_ptr(), power_len: 1, gauss: g.as_ptr(), gauss_len: 1, nonanalytic: n.as_ptr(), nonanalytic_len: 1 };
                let ci = Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[IdealPower { n: 1.0, t: -1.0 }], planck: &[PlanckEinstein { v: 1.0, theta: 2.0 }] };
                let cr = Residual { power: &[PowerTerm { n: 0.5, d: 1, t: 1.0, l: 0, gamma: 0.0 }], gauss: &[GaussTerm { n: 0.1, d: 2, t: 1.0, eta: 1.0, beta: 1.0, gamma: 1.0, epsilon: 1.0 }], nonanalytic: &[NonAnalyticTerm { n: -0.01, a: 3.5, b: 0.9, beta: 0.3, big_a: 0.3, big_b: 0.2, big_c: 30.0, big_d: 600.0 }] };
                let marker = derivs_of(Derivs::<$t> { a: 7.0, a_d: 7.0, a_t: 7.0, a_dd: 7.0, a_dt: 7.0, a_tt: 7.0 });
                let mut out = marker;
                macro_rules! call {
                    ($f:ident, $($arg:expr),*) => {{
                        // SAFETY: inputs are live arrays or deliberately null; out is writable.
                        unsafe { $f($($arg,)* &raw mut out) }
                    }};
                }
                macro_rules! compare {
                    ($code:expr, $expected:expr) => {{
                        let expected: Result<Derivs<$t>, Error> = $expected;
                        match expected {
                            Ok(d) => { assert_eq!($code, 0); let e = derivs_of(d); for (a,b) in [out.a,out.a_d,out.a_t,out.a_dd,out.a_dt,out.a_tt].into_iter().zip([e.a,e.a_d,e.a_t,e.a_dd,e.a_dt,e.a_tt]) { assert_eq!(a.to_bits(), b.to_bits()); } }
                            Err(e) => { out = marker; assert_eq!($code, error_code(&e, &[])); assert_eq!(out, marker); }
                        }
                    }};
                }
                for (delta,tau) in [(0.5,1.2),(1.0,1.0),(2.5,0.8)] {
                    compare!(call!($ideal, &raw const ideal, delta, tau), ricemath_helmholtz::alpha0(&ci,delta,tau));
                    compare!(call!($res, &raw const res, delta, tau), ricemath_helmholtz::alphar(&cr,delta,tau));
                    compare!(call!($power, p.as_ptr(), 1, delta, tau), ricemath_helmholtz::power_terms(cr.power,delta,tau));
                    compare!(call!($gauss, g.as_ptr(), 1, delta, tau), ricemath_helmholtz::gauss_terms(cr.gauss,delta,tau));
                    compare!(call!($non, n.as_ptr(), 1, delta, tau), ricemath_helmholtz::nonanalytic_terms(cr.nonanalytic,delta,tau));
                }
                let empty = RmHelmholtzResidual { power: ptr::null(), power_len: 0, gauss: ptr::null(), gauss_len: 0, nonanalytic: ptr::null(), nonanalytic_len: 0 };
                compare!(call!($res, &raw const empty, 1.0, 1.0), Ok(Derivs::zero()));
                out = marker;
                assert_eq!(call!($ideal, &raw const ideal, 0.0, 1.0), 513);
                assert_eq!(call!($ideal, &raw const ideal, 1.0, 0.0), 769);
                assert_eq!(call!($power, p.as_ptr(), 1, 1.0, 0.0), 1025);
                let bad_pe = [RmHelmholtzPlanckEinstein { theta: 0.0, ..pe[0] }];
                let bad_i = RmHelmholtzIdeal { planck: bad_pe.as_ptr(), ..ideal };
                assert_eq!(call!($ideal, &raw const bad_i, 1.0, 1.0), 257);
                for bad in [RmHelmholtzPowerTerm { d: 0, ..p[0] }, RmHelmholtzPowerTerm { t: <$t>::NAN, ..p[0] }] {
                    assert_eq!(call!($power, &raw const bad, 1, 1.0, 1.0), 257);
                }
                let long = RmHelmholtzIdeal { power_len: 65, ..ideal };
                assert_eq!(call!($ideal, &raw const long, 1.0, 1.0), 257);
                let missing = RmHelmholtzResidual { power_len: 1, ..empty };
                assert_eq!(call!($res, &raw const missing, 1.0, 1.0), 260);
                assert_eq!(call!($power, ptr::null(), 0, 1.0, 1.0), 260);
                // SAFETY: ideal is live; null output must be rejected before use.
                assert_eq!(unsafe { $ideal(&raw const ideal, 1.0, 1.0, ptr::null_mut()) }, 1028);
                assert_eq!(out, marker);
            }
        };
    }
    precision!(double, f64, rm_helmholtz_alpha0, rm_helmholtz_alphar, rm_helmholtz_power_terms, rm_helmholtz_gauss_terms, rm_helmholtz_nonanalytic_terms);
    precision!(single, f32, rm_helmholtz_alpha0_f32, rm_helmholtz_alphar_f32, rm_helmholtz_power_terms_f32, rm_helmholtz_gauss_terms_f32, rm_helmholtz_nonanalytic_terms_f32);
    #[test]
    fn codes_and_version() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "tau", reason: "test" }, &["ideal", "delta", "tau", "out"]), 769);
        assert_eq!(rm_helmholtz_error_kind(1028), 4);
        for (code, name) in [(0,"ok"),(1,"invalid_input"),(2,"no_value"),(3,"no_convergence"),(4,"null_pointer"),(5,"panic"),(6,"unknown_error"),(99,"unknown")] {
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_helmholtz_error_kind_name(code)) }.to_bytes(), name.as_bytes());
        }
        // SAFETY: version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_helmholtz_version()) }.to_bytes(), ricemath_helmholtz::VERSION.as_bytes());
    }
    #[test]
    fn layouts() {
        macro_rules! layout {
            ($s:ident, $t:ty, $size:expr, $($field:ident: $off:expr),* $(,)?) => { assert_eq!(size_of::<$s<$t>>(), $size); $(assert_eq!(offset_of!($s<$t>, $field), $off);)* };
        }
        layout!(RmHelmholtzIdealPower, f64, 16, n:0,t:8); layout!(RmHelmholtzIdealPower, f32, 8, n:0,t:4);
        layout!(RmHelmholtzPlanckEinstein, f64, 16, v:0,theta:8); layout!(RmHelmholtzPlanckEinstein, f32, 8, v:0,theta:4);
        layout!(RmHelmholtzPowerTerm, f64, 40, n:0,d:8,t:16,l:24,gamma:32); layout!(RmHelmholtzPowerTerm, f32, 20, n:0,d:4,t:8,l:12,gamma:16);
        layout!(RmHelmholtzGaussTerm, f64, 56, d:8,t:16,epsilon:48); layout!(RmHelmholtzGaussTerm, f32, 28, epsilon:24);
        layout!(RmHelmholtzNonAnalyticTerm, f64, 64, big_d:56); layout!(RmHelmholtzNonAnalyticTerm, f32, 32, big_d:28);
        layout!(RmHelmholtzDerivs, f64, 48, a_tt:40); layout!(RmHelmholtzDerivs, f32, 24, a_tt:20);
        #[cfg(target_pointer_width = "64")]
        { layout!(RmHelmholtzIdeal, f64, 56, power:24,planck:40); layout!(RmHelmholtzIdeal, f32, 48, power:16,planck:32);
          layout!(RmHelmholtzResidual, f64, 48, gauss:16,nonanalytic:32); layout!(RmHelmholtzResidual, f32, 48, gauss:16,nonanalytic:32); }
    }
}
