//! Deterministic concurrent replay with caller-owned outputs and error details.
#[cfg(test)]
mod tests {
    use ricemath_helmholtz::Float;
    use ricemath_helmholtz_capi::*;
    use std::collections::BTreeMap;
    fn table(text: &str) -> Vec<BTreeMap<&str, &str>> {
        let mut lines = text
            .lines()
            .filter(|s| !s.starts_with('#') && !s.is_empty());
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        lines
            .map(|line| columns.iter().copied().zip(line.split('\t')).collect())
            .collect()
    }
    fn number(s: &str) -> f64 {
        s.parse::<f64>().unwrap()
    }
    fn integer(v: f64) -> u32 {
        format!("{v:.0}").parse().unwrap()
    }
    fn field(kind: &str, code: f64, name: &str) -> Vec<Vec<f64>> {
        let rows = table(include_str!("../../tests/fixtures/cases.tsv"));
        let code = integer(code).to_string();
        let row = rows
            .iter()
            .find(|r| r["kind"] == kind && r["code"] == code && r["field"] == name)
            .unwrap();
        if row["values"] == "-" {
            return vec![];
        }
        row["values"]
            .split(';')
            .map(|g| g.split(',').map(number).collect())
            .collect()
    }
    #[derive(Clone)]
    struct Data<T> {
        scalars: Vec<T>,
        constants: Vec<T>,
        ideal: Vec<RmHelmholtzIdealPower<T>>,
        planck: Vec<RmHelmholtzPlanckEinstein<T>>,
        power: Vec<RmHelmholtzPowerTerm<T>>,
        gauss: Vec<RmHelmholtzGaussTerm<T>>,
        nonanalytic: Vec<RmHelmholtzNonAnalyticTerm<T>>,
        ancillary: Vec<RmHelmholtzAncillaryTerm<T>>,
    }
    macro_rules! terms {
    ($kind:literal, $code:expr, $name:literal, $c:ident, $r:ident; $($f:ident: $i:literal => $convert:expr),*) => {{
        let groups = if $code == 0.0 { vec![] } else { field($kind, $code, $name) };
        groups.iter().map(|g| $c { $($f: ($convert)(g[$i]),)* }).collect()
    }};
}
    impl<T: Float> Data<T> {
        fn new(function: &str, code: f64) -> Self {
            let fluid = !matches!(
                function,
                "alpha0" | "power_terms" | "gauss_terms" | "nonanalytic_terms"
            ) && !function.starts_with("ancillary_");
            let one = |name: &str| field("fluid", if fluid { code } else { 1.0 }, name)[0][0];
            let select = |name: &str| {
                if function == name || (name == "ideal" && function == "alpha0") {
                    code
                } else {
                    one(name)
                }
            };
            let ideal = select("ideal");
            Self {
                scalars: [
                    "t_red",
                    "rho_red",
                    "r",
                    "molar_mass",
                    "t_crit",
                    "p_crit",
                    "rho_crit",
                    "rho_max",
                ]
                .map(|n| T::from_f64(one(n)))
                .to_vec(),
                constants: field("ideal", ideal, "const")[0]
                    .iter()
                    .copied()
                    .map(T::from_f64)
                    .collect(),
                ideal: terms!("ideal", ideal, "power", RmHelmholtzIdealPower, IdealPower; n: 0 => T::from_f64, t: 1 => T::from_f64),
                planck: terms!("ideal", ideal, "planck", RmHelmholtzPlanckEinstein, PlanckEinstein; v: 0 => T::from_f64, theta: 1 => T::from_f64),
                power: terms!("power", if function == "power_terms" { code } else { one("power") }, "terms", RmHelmholtzPowerTerm, PowerTerm; n: 0 => T::from_f64, d: 1 => integer, t: 2 => T::from_f64, l: 3 => integer, gamma: 4 => T::from_f64),
                gauss: terms!("gauss", if function == "gauss_terms" { code } else { one("gauss") }, "terms", RmHelmholtzGaussTerm, GaussTerm; n: 0 => T::from_f64, d: 1 => integer, t: 2 => T::from_f64, eta: 3 => T::from_f64, beta: 4 => T::from_f64, gamma: 5 => T::from_f64, epsilon: 6 => T::from_f64),
                nonanalytic: terms!("nonanalytic", if function == "nonanalytic_terms" { code } else { one("nonanalytic") }, "terms", RmHelmholtzNonAnalyticTerm, NonAnalyticTerm; n: 0 => T::from_f64, a: 1 => T::from_f64, b: 2 => T::from_f64, beta: 3 => T::from_f64, big_a: 4 => T::from_f64, big_b: 5 => T::from_f64, big_c: 6 => T::from_f64, big_d: 7 => T::from_f64),
                ancillary: terms!("ancillary", if function.starts_with("ancillary_") { code } else { 1.0 }, "terms", RmHelmholtzAncillaryTerm, AncillaryTerm; n: 0 => T::from_f64, t: 1 => T::from_f64),
            }
        }
        fn c_ideal(&self) -> RmHelmholtzIdeal<T> {
            RmHelmholtzIdeal {
                a1: self.constants[0],
                a2: self.constants[1],
                c: self.constants[2],
                power: self.ideal.as_ptr(),
                power_len: self.ideal.len(),
                planck: self.planck.as_ptr(),
                planck_len: self.planck.len(),
            }
        }
        fn c_residual(&self) -> RmHelmholtzResidual<T> {
            RmHelmholtzResidual {
                power: self.power.as_ptr(),
                power_len: self.power.len(),
                gauss: self.gauss.as_ptr(),
                gauss_len: self.gauss.len(),
                nonanalytic: self.nonanalytic.as_ptr(),
                nonanalytic_len: self.nonanalytic.len(),
            }
        }
        fn c_fluid(&self) -> RmHelmholtzFluid<T> {
            let s = &self.scalars;
            RmHelmholtzFluid {
                t_red: s[0],
                rho_red: s[1],
                r: s[2],
                molar_mass: s[3],
                t_crit: s[4],
                p_crit: s[5],
                rho_crit: s[6],
                rho_max: s[7],
                ideal: self.c_ideal(),
                residual: self.c_residual(),
            }
        }
    }
    trait Raw {
        fn raw(self) -> u64;
    }
    impl Raw for f64 {
        fn raw(self) -> u64 {
            self.to_bits()
        }
    }
    impl Raw for f32 {
        fn raw(self) -> u64 {
            u64::from(self.to_bits())
        }
    }
    impl Raw for u32 {
        fn raw(self) -> u64 {
            u64::from(self)
        }
    }
    fn dirty_detail() -> RmHelmholtzErrorDetail {
        RmHelmholtzErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }
    macro_rules! threads {
    ($d:tt; $test:ident, $t:ty, $file:literal; $state:ident, $density:ident, $sat:ident, $power:ident, $ancillary:ident) => {
        #[test]
        fn $test() {
            fn run(function: &str, d: &Data<$t>, a: &[$t]) -> (i32, Vec<u64>, RmHelmholtzErrorDetail) {
                let mut detail = dirty_detail();
                macro_rules! call {
                    ($d c:ident, $d out:expr; $d ($d arg:expr),*; $d ($d field:ident),*) => {{
                        let mut out = $d out;
                        // SAFETY: shared input vectors outlive the call; output and detail are private to this call.
                        let code = unsafe { $d c($d ($d arg,)* &raw mut out, &raw mut detail) };
                        (code, vec![$d (out.$d field.raw(),)*], detail)
                    }};
                }
                macro_rules! scalar {
                    ($d c:ident; $d ($d arg:expr),*) => {{
                        let mut out: $t = -123.0;
                        // SAFETY: shared input vectors outlive the call; output and detail are private to this call.
                        let code = unsafe { $d c($d ($d arg,)* &raw mut out, &raw mut detail) };
                        (code, vec![out.raw()], detail)
                    }};
                }
                match function {
                    "state" => call!($state, RmHelmholtzState { p:-123.0,z:-123.0,u:-123.0,h:-123.0,s:-123.0,a:-123.0,g:-123.0,cv:-123.0,cp:-123.0,w:-123.0,dp_drho:-123.0,dp_dt:-123.0,ln_phi:-123.0 }; &d.c_fluid(),a[1],a[2]; p,z,u,h,s,a,g,cv,cp,w,dp_drho,dp_dt,ln_phi),
                    "density_pt" => scalar!($density; &d.c_fluid(),a[1],a[2],i32::try_from(integer(a[3].to_f64())).unwrap()),
                    "saturation_t" => call!($sat, RmHelmholtzSaturation { p:-123.0,rho_l:-123.0,rho_v:-123.0,iterations:u32::MAX }; &d.c_fluid(),a[1],a[2],a[3]; p,rho_l,rho_v,iterations),
                    "power_terms" => call!($power, RmHelmholtzDerivs { a:-123.0,a_d:-123.0,a_t:-123.0,a_dd:-123.0,a_dt:-123.0,a_tt:-123.0 }; d.power.as_ptr(),d.power.len(),a[1],a[2]; a,a_d,a_t,a_dd,a_dt,a_tt),
                    "ancillary_pressure" => scalar!($ancillary; d.ancillary.as_ptr(),d.ancillary.len(),a[1],a[2],a[3]),
                    _ => panic!("unknown function {function}"),
                }
            }
            let mut data = BTreeMap::new();
            let rows: Vec<_> = table(include_str!($file)).into_iter().filter(|r| matches!(r["function"], "state" | "density_pt" | "saturation_t" | "power_terms" | "ancillary_pressure")).map(|r| {
                let function = r["function"];
                let args: Vec<$t> = (1..=7).map(|i| format!("a{i}")).map(|k| r[k.as_str()]).filter(|v| *v != "-").map(number).map(<$t>::from_f64).collect();
                let key = (function, integer(args[0].to_f64()));
                data.entry(key).or_insert_with(|| Data::<$t>::new(function, args[0].to_f64()));
                (key, args, r["error"])
            }).collect();
            let baseline: Vec<_> = rows.iter().map(|(key,a,_)| run(key.0,&data[key],a)).collect();
            for ((_,_,error), (code,_,_)) in rows.iter().zip(&baseline) { assert_eq!(rm_helmholtz_error_kind(*code) != 0, *error != "-"); }
            assert!(rows.iter().any(|(key,_,error)| key.0 == "state" && *error == "NoValue"));
            assert!(rows.iter().any(|(key,_,error)| key.0 == "saturation_t" && error.starts_with("InvalidInput:")));
            std::thread::scope(|scope| {
                for worker in 0..4 {
                    let (rows, data, baseline) = (&rows, &data, &baseline);
                    scope.spawn(move || { for round in 0..3 { for offset in 0..rows.len() {
                        let i = (worker * rows.len() / 4 + round + offset) % rows.len();
                        let (key,a,_) = &rows[i];
                        assert_eq!(run(key.0,&data[key],a), baseline[i], "{} row {i}, worker {worker}, round {round}", key.0);
                    } } });
                }
            });
            println!("{}: {} rows, {} C calls (baseline plus four threads, three rounds)", stringify!($test), rows.len(), rows.len()*13);
        }
    };
    }
    threads!($; threads_f64, f64, "../../tests/fixtures/values.tsv"; rm_helmholtz_state, rm_helmholtz_density_pt, rm_helmholtz_saturation_t, rm_helmholtz_power_terms, rm_helmholtz_ancillary_pressure);
    threads!($; threads_f32, f32, "../../tests/fixtures/values_f32.tsv"; rm_helmholtz_state_f32, rm_helmholtz_density_pt_f32, rm_helmholtz_saturation_t_f32, rm_helmholtz_power_terms_f32, rm_helmholtz_ancillary_pressure_f32);
}
