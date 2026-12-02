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
