//! Bitwise replay of both fixture precisions through the exported C boundary.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_helmholtz::{self as core_api, *};
    use ricemath_helmholtz_capi::*;
    use std::collections::BTreeMap;
    use std::time::Instant;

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
    type Terms<C, R> = (Vec<C>, Vec<R>);
    #[derive(Clone)]
    struct Data<T> {
        control: Control,
        scalars: Vec<T>,
        constants: Vec<T>,
        ideal: Terms<RmHelmholtzIdealPower<T>, IdealPower<T>>,
        planck: Terms<RmHelmholtzPlanckEinstein<T>, PlanckEinstein<T>>,
        power: Terms<RmHelmholtzPowerTerm<T>, PowerTerm<T>>,
        gauss: Terms<RmHelmholtzGaussTerm<T>, GaussTerm<T>>,
        nonanalytic: Terms<RmHelmholtzNonAnalyticTerm<T>, NonAnalyticTerm<T>>,
        ancillary: Terms<RmHelmholtzAncillaryTerm<T>, AncillaryTerm<T>>,
    }
    macro_rules! terms {
    ($kind:literal, $code:expr, $name:literal, $c:ident, $r:ident; $($f:ident: $i:literal => $convert:expr),*) => {{
        let groups = if $code == 0.0 { vec![] } else { field($kind, $code, $name) };
        groups.iter().map(|g| ($c { $($f: ($convert)(g[$i]),)* }, $r { $($f: ($convert)(g[$i]),)* })).unzip()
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
                control: Control::default(),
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
        fn ideal(&self) -> Ideal<'_, T> {
            Ideal {
                a1: self.constants[0],
                a2: self.constants[1],
                c: self.constants[2],
                power: &self.ideal.1,
                planck: &self.planck.1,
            }
        }
        fn c_ideal(&self) -> RmHelmholtzIdeal<T> {
            RmHelmholtzIdeal {
                a1: self.constants[0],
                a2: self.constants[1],
                c: self.constants[2],
                power: self.control.array("ideal", self.ideal.0.as_ptr()),
                power_len: self.control.len("ideal", self.ideal.0.len()),
                planck: self.control.array("planck", self.planck.0.as_ptr()),
                planck_len: self.control.len("planck", self.planck.0.len()),
            }
        }
        fn residual(&self) -> Residual<'_, T> {
            Residual {
                power: &self.power.1,
                gauss: &self.gauss.1,
                nonanalytic: &self.nonanalytic.1,
            }
        }
        fn c_residual(&self) -> RmHelmholtzResidual<T> {
            RmHelmholtzResidual {
                power: self.control.array("power", self.power.0.as_ptr()),
                power_len: self.control.len("power", self.power.0.len()),
                gauss: self.control.array("gauss", self.gauss.0.as_ptr()),
                gauss_len: self.control.len("gauss", self.gauss.0.len()),
                nonanalytic: self
                    .control
                    .array("nonanalytic", self.nonanalytic.0.as_ptr()),
                nonanalytic_len: self.control.len("nonanalytic", self.nonanalytic.0.len()),
            }
        }
        fn fluid(&self) -> Fluid<'_, T> {
            let s = &self.scalars;
            Fluid {
                t_red: s[0],
                rho_red: s[1],
                r: s[2],
                molar_mass: s[3],
                t_crit: s[4],
                p_crit: s[5],
                rho_crit: s[6],
                rho_max: s[7],
                ideal: self.ideal(),
                residual: self.residual(),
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
    trait Bits {
        fn bits(&self) -> Vec<u64>;
    }
    trait Marker {
        fn marker() -> Self;
    }
    macro_rules! output {
    ($c:ident, $r:ident; $($f:ident),*; $($i:ident),*) => {
        impl<T: Float> Marker for $c<T> { fn marker() -> Self { Self { $($f: T::from_f64(-123.0),)* $($i: !0,)* } } }
        impl<T: Float> Bits for $c<T> { fn bits(&self) -> Vec<u64> { vec![$(self.$f.to_f64().to_bits(),)* $(u64::from(self.$i),)*] } }
        impl<T: Float> Bits for $r<T> { fn bits(&self) -> Vec<u64> { vec![$(self.$f.to_f64().to_bits(),)* $(u64::from(self.$i),)*] } }
    };
}
    output!(RmHelmholtzDerivs, Derivs; a, a_d, a_t, a_dd, a_dt, a_tt;);
    output!(RmHelmholtzState, State; p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi;);
    output!(RmHelmholtzSaturation, Saturation; p, rho_l, rho_v; iterations);
    output!(RmHelmholtzSaturationP, SaturationP; t, rho_l, rho_v; iterations);
    macro_rules! scalar {
        ($t:ty) => {
            impl Bits for $t {
                fn bits(&self) -> Vec<u64> {
                    vec![self.to_f64().to_bits()]
                }
            }
            impl Marker for $t {
                fn marker() -> Self {
                    -123.0
                }
            }
        };
    }
    scalar!(f64);
    scalar!(f32);
    impl<T: Float> Marker for RmHelmholtzFlash<T> {
        fn marker() -> Self {
            Self {
                phase: -1,
                rho: T::from_f64(-123.0),
                state: RmHelmholtzState::marker(),
            }
        }
    }
    fn flash_bits<T: Float>(rho: T, phase: i32, state: &impl Bits) -> Vec<u64> {
        let mut bits = vec![
            rho.to_f64().to_bits(),
            u64::from(u32::from_ne_bytes(phase.to_ne_bytes())),
        ];
        bits.extend(state.bits());
        bits
    }
    impl<T: Float> Bits for RmHelmholtzFlash<T> {
        fn bits(&self) -> Vec<u64> {
            flash_bits(self.rho, self.phase, &self.state)
        }
    }
    impl<T: Float> Bits for PtFlash<T> {
        fn bits(&self) -> Vec<u64> {
            let phase = match self.phase {
                FlashPhase::Liquid => 0,
                FlashPhase::Vapor => 1,
                FlashPhase::Supercritical => 2,
                _ => panic!("unknown phase"),
            };
            flash_bits(self.rho, phase, &self.state)
        }
    }
    fn detail(code: i32) -> RmHelmholtzErrorDetail {
        RmHelmholtzErrorDetail {
            code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
    fn check<R: Bits, C: Bits + Marker>(
        control: &Control,
        result: Result<R, Error>,
        structural: Result<(), Error>,
        inputs: &[&str],
        expected: &str,
        mut call: impl FnMut(&mut C, *mut RmHelmholtzErrorDetail) -> i32,
    ) -> bool {
        let mut out = C::marker();
        let mut d = RmHelmholtzErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [7; 32],
            reason: [7; 128],
        };
        let code = call(&mut out, &raw mut d);
        let (mut want, mut bits) = match result {
            Ok(r) => (detail(0), r.bits()),
            Err(e) => {
                let mut want = fault_of(&e, inputs).detail();
                assert_eq!(want.code, error_code(&e, inputs));
                if let Err(e) = structural {
                    want = fault_of(&e, &[]).detail();
                    want.code = 257;
                }
                (want, C::marker().bits())
            }
        };
        if let Some(override_detail) = control.want {
            want = override_detail;
            bits = C::marker().bits();
        }
        let fixture_code = if expected == "*" {
            want.code
        } else if expected == "-" {
            0
        } else if expected == "NoValue" {
            2
        } else {
            let name = expected.strip_prefix("InvalidInput:").unwrap();
            1 + 256 * i32::try_from(inputs.iter().position(|n| *n == name).unwrap() + 1).unwrap()
        };
        let mut valid = code == want.code
            && code == fixture_code
            && d == want
            && d.expected_value.to_bits() == want.expected_value.to_bits()
            && d.found_value.to_bits() == want.found_value.to_bits()
            && out.bits() == bits;
        {
            let mut fresh = C::marker();
            valid &= call(&mut fresh, ptr::null_mut()) == code && fresh.bits() == bits;
        }
        valid
    }
    macro_rules! invoke {
    ($c:ident, $out:expr, $detail:ident; $($arg:expr),*) => {{
        // SAFETY: all coefficient vectors outlive the call; outputs and detail are exclusive and disjoint.
        unsafe { $c($($arg,)* $out, $detail) }
    }};
}
    macro_rules! shape {
    ($core:ident, $c:ident, $d:ident, $a:ident, $error:ident; model $m:ident $cm:ident) => {
        check(&$d.control, core_api::$core(&$d.$m(), $a[1], $a[2]), $d.$m().check(), &["model", "delta", "tau", "out"], $error,
            |out, detail| invoke!($c, $d.control.output(out), detail; $d.control.input(&$d.$cm()), $a[1], $a[2]))
    };
    ($core:ident, $c:ident, $d:ident, $a:ident, $error:ident; terms $f:ident) => {
        check(&$d.control, core_api::$core(&$d.$f.1, $a[1], $a[2]), $d.residual().check(), &["terms", "terms_len", "delta", "tau", "out"], $error,
            |out, detail| invoke!($c, $d.control.output(out), detail; $d.control.input_array($d.control.array(stringify!($f), $d.$f.0.as_ptr())), $d.control.len(stringify!($f), $d.$f.0.len()), $a[1], $a[2]))
    };
    ($core:ident, $c:ident, $d:ident, $a:ident, $error:ident; ancillary $crit:literal) => {
        check(&$d.control, core_api::$core(&$d.ancillary.1, $a[1], $a[2], $a[3]), core_api::$core(&$d.ancillary.1, 1.0, 1.0, 0.5).map(|_| ()), &["terms", "terms_len", "t_crit", $crit, "t", "out"], $error,
            |out, detail| invoke!($c, $d.control.output(out), detail; $d.control.input_array($d.control.array("ancillary", $d.ancillary.0.as_ptr())), $d.control.len("ancillary", $d.ancillary.0.len()), $a[1], $a[2], $a[3]))
    };
    ($core:ident, $c:ident, $d:ident, $a:ident, $error:ident; density) => {{
        let phase = integer($a[3].to_f64());
        let p = match phase { 0 => Phase::Liquid, 1 => Phase::Vapor, 2 => Phase::Stable, _ => panic!("unknown phase") };
        check(&$d.control, core_api::$core(&$d.fluid(), $a[1], $a[2], p), $d.fluid().check(), &["fluid", "p", "t", "phase", "out"], $error,
            |out, detail| invoke!($c, $d.control.output(out), detail; $d.control.input(&$d.c_fluid()), $a[1], $a[2], $d.control.phase.unwrap_or(i32::try_from(phase).unwrap())))
    }};
    ($core:ident, $c:ident, $d:ident, $a:ident, $error:ident; fluid $($i:literal => $name:literal),*) => {
        check(&$d.control, core_api::$core(&$d.fluid(), $($a[$i]),*), $d.fluid().check(), &["fluid", $($name,)* "out"], $error,
            |out, detail| invoke!($c, $d.control.output(out), detail; $d.control.input(&$d.c_fluid()), $($a[$i]),*))
    };
}
    macro_rules! functions {
    ($use:ident; $($prefix:tt)*) => { $use! { $($prefix)*
        alpha0, rm_helmholtz_alpha0, rm_helmholtz_alpha0_f32, (456,456,6); [model ideal c_ideal];
        alphar, rm_helmholtz_alphar, rm_helmholtz_alphar_f32, (417,417,3); [model residual c_residual];
        power_terms, rm_helmholtz_power_terms, rm_helmholtz_power_terms_f32, (438,438,6); [terms power];
        gauss_terms, rm_helmholtz_gauss_terms, rm_helmholtz_gauss_terms_f32, (292,288,4); [terms gauss];
        nonanalytic_terms, rm_helmholtz_nonanalytic_terms, rm_helmholtz_nonanalytic_terms_f32, (414,324,6); [terms nonanalytic];
        ancillary_pressure, rm_helmholtz_ancillary_pressure, rm_helmholtz_ancillary_pressure_f32, (11,11,3); [ancillary "p_crit"];
        ancillary_liquid_density, rm_helmholtz_ancillary_liquid_density, rm_helmholtz_ancillary_liquid_density_f32, (11,11,3); [ancillary "rho_crit"];
        ancillary_vapor_density, rm_helmholtz_ancillary_vapor_density, rm_helmholtz_ancillary_vapor_density_f32, (11,11,3); [ancillary "rho_crit"];
        state, rm_helmholtz_state, rm_helmholtz_state_f32, (940,940,17); [fluid 1=>"t", 2=>"rho"];
        density_pt, rm_helmholtz_density_pt, rm_helmholtz_density_pt_f32, (90,90,6); [density];
        flash_pt, rm_helmholtz_flash_pt, rm_helmholtz_flash_pt_f32, (212,212,2); [fluid 1=>"p", 2=>"t"];
        saturation_t, rm_helmholtz_saturation_t, rm_helmholtz_saturation_t_f32, (36,35,6); [fluid 1=>"t", 2=>"rho_l0", 3=>"rho_v0"];
        saturation_p, rm_helmholtz_saturation_p, rm_helmholtz_saturation_p_f32, (28,28,4); [fluid 1=>"p", 2=>"t0", 3=>"rho_l0", 4=>"rho_v0"];
        virial_b, rm_helmholtz_virial_b, rm_helmholtz_virial_b_f32, (14,14,2); [fluid 1=>"t"];
        virial_c, rm_helmholtz_virial_c, rm_helmholtz_virial_c_f32, (14,14,2); [fluid 1=>"t"];
        boyle_temperature, rm_helmholtz_boyle_temperature, rm_helmholtz_boyle_temperature_f32, (6,6,4); [fluid 1=>"t_lo", 2=>"t_hi"];
    } };
}
    macro_rules! precision {
    ($test:ident, $t:ty, $file:literal, $pick:tt, $total:literal; $( $core:ident, $c64:ident, $c32:ident, ($n64:literal,$n32:literal,$errors:literal); [$($shape:tt)*]; )*) => {
        #[test]
        fn $test() {
            let start = Instant::now();
            let mut counts = BTreeMap::<&str, (usize,usize)>::new();
            let mut data = BTreeMap::new();
            let mut failures = Vec::new();
            for row in table(include_str!($file)) {
                let function = row["function"];
                let args: Vec<_> = (1..=7).map(|i| format!("a{i}")).map(|k| row[k.as_str()]).filter(|v| *v != "-").map(number).collect();
                let a: Vec<$t> = args.iter().copied().map(<$t>::from_f64).collect();
                let d = data.entry((function, integer(args[0]))).or_insert_with(|| Data::<$t>::new(function, args[0]));
                let error = row["error"];
                let valid = match function {
                    $(stringify!($core) => precision!(@run $pick; $core, $c64, $c32, d, a, error; $($shape)*),)*
                    _ => panic!("unknown function {function}"),
                };
                let count = counts.entry(function).or_default(); count.0 += 1; count.1 += usize::from(error != "-");
                if !valid { failures.push(format!("{}: {function} {args:?}", $file)); }
            }
            $(assert_eq!(counts[stringify!($core)], (precision!(@pick $pick; $n64,$n32),$errors), "{} {}", $file, stringify!($core));)*
            let total = counts.values().fold((0,0), |a,b| (a.0+b.0,a.1+b.1));
            println!("{}: {total:?}, {counts:?}, {:?}", $file, start.elapsed());
            assert_eq!(total, ($total,77));
            assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            assert!(start.elapsed().as_secs() < 60);
        }
    };
    (@run f64; $core:ident, $x:ident, $y:ident, $d:ident, $a:ident, $e:ident; $($shape:tt)*) => { shape!($core, $x, $d, $a, $e; $($shape)*) };
    (@run f32; $core:ident, $x:ident, $y:ident, $d:ident, $a:ident, $e:ident; $($shape:tt)*) => { shape!($core, $y, $d, $a, $e; $($shape)*) };
    (@pick f64; $x:tt, $y:tt) => { $x };
    (@pick f32; $x:tt, $y:tt) => { $y };
}
    functions!(precision; replay_f64, f64, "../../tests/fixtures/values.tsv", f64, 3390;);
    functions!(precision; replay_f32, f32, "../../tests/fixtures/values_f32.tsv", f32, 3295;);
    #[derive(Clone, Default)]
    struct Control {
        null_input: bool,
        null_output: bool,
        array: &'static str,
        length: Option<usize>,
        null_array: bool,
        phase: Option<i32>,
        want: Option<RmHelmholtzErrorDetail>,
    }
    impl Control {
        fn input<C>(&self, p: &C) -> *const C {
            self.input_array(p)
        }
        fn input_array<C>(&self, p: *const C) -> *const C {
            if self.null_input { ptr::null() } else { p }
        }
        fn output<C>(&self, p: &mut C) -> *mut C {
            if self.null_output { ptr::null_mut() } else { p }
        }
        fn array<C>(&self, name: &str, p: *const C) -> *const C {
            if self.array == name && self.null_array {
                ptr::null()
            } else {
                p
            }
        }
        fn len(&self, name: &str, len: usize) -> usize {
            if self.array == name {
                self.length.unwrap_or(len)
            } else {
                len
            }
        }
    }
    fn boundary_detail(code: i32, field: &str, reason: &str) -> RmHelmholtzErrorDetail {
        let mut d = detail(code);
        for (dst, byte) in d.field.iter_mut().zip(field.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
        for (dst, byte) in d.reason.iter_mut().zip(reason.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
        d
    }
    impl<T: Float> Data<T> {
        fn group<C: Copy, R: Copy>(
            &self,
            name: &'static str,
            nested: bool,
            terms: impl Fn(&mut Self) -> &mut Terms<C, R>,
            edits: &[fn(&mut Self)],
        ) -> Vec<Self> {
            let mut base = self.clone();
            let (c, r) = terms(&mut base);
            let (Some(&c), Some(&r)) = (c.first(), r.first()) else {
                return vec![];
            };
            let mut result: Vec<_> = edits
                .iter()
                .map(|edit| {
                    let mut d = self.clone();
                    edit(&mut d);
                    d
                })
                .collect();
            let field = if nested {
                if name == "ideal" { "power" } else { name }
            } else {
                "terms"
            };
            for len in [0, 1, 64, 65] {
                let mut d = self.clone();
                d.control.array = name;
                let (cs, rs) = terms(&mut d);
                if len >= 64 {
                    cs.resize(len, c);
                    rs.resize(len, r);
                    if len == 65 {
                        let mut want =
                            boundary_detail(257, field, "the array has more than 64 terms");
                        want.set = 3;
                        want.expected = 64;
                        want.found = 65;
                        d.control.want = Some(want);
                    }
                } else if nested {
                    if len == 0 {
                        rs.clear();
                    }
                    d.control.null_array = true;
                    d.control.length = Some(len);
                    if len == 1 {
                        d.control.want = Some(boundary_detail(260, field, "the pointer is null"));
                    }
                } else {
                    continue;
                }
                result.push(d);
            }
            result
        }
        fn variants(&self, function: &str) -> Vec<Self> {
            let mut result = Vec::new();
            let fluid = !matches!(
                function,
                "alpha0" | "alphar" | "power_terms" | "gauss_terms" | "nonanalytic_terms"
            ) && !function.starts_with("ancillary_");
            if fluid {
                for i in 0..8 {
                    let mut d = self.clone();
                    d.scalars[i] = T::from_f64(f64::NAN);
                    result.push(d);
                }
            }
            if fluid || function == "alpha0" {
                for i in 0..3 {
                    let mut d = self.clone();
                    d.constants[i] = T::from_f64(f64::NAN);
                    result.push(d);
                }
            }
            let nested = fluid || matches!(function, "alpha0" | "alphar");
            macro_rules! group {
                ($g:ident, $used:expr; $($f:ident => $value:expr),*) => {
                    if $used { result.extend(self.group(stringify!($g), nested, |d| &mut d.$g,
                        &[$(|d| { d.$g.0[0].$f = $value; d.$g.1[0].$f = $value; }),*])); }
                };
            }
            group!(ideal, fluid || function == "alpha0"; n=>T::from_f64(f64::NAN), t=>T::from_f64(f64::NAN));
            group!(planck, fluid || function == "alpha0"; v=>T::from_f64(f64::NAN), theta=>T::from_f64(f64::NAN), theta=>T::ZERO);
            group!(power, fluid || matches!(function, "alphar" | "power_terms"); n=>T::from_f64(f64::NAN), t=>T::from_f64(f64::NAN), gamma=>T::from_f64(f64::NAN), d=>0, d=>65, l=>65);
            group!(gauss, fluid || matches!(function, "alphar" | "gauss_terms"); n=>T::from_f64(f64::NAN), t=>T::from_f64(f64::NAN), eta=>T::from_f64(f64::NAN), beta=>T::from_f64(f64::NAN), gamma=>T::from_f64(f64::NAN), epsilon=>T::from_f64(f64::NAN), d=>0, d=>65);
            group!(nonanalytic, fluid || matches!(function, "alphar" | "nonanalytic_terms"); n=>T::from_f64(f64::NAN), a=>T::from_f64(f64::NAN), b=>T::from_f64(f64::NAN), beta=>T::from_f64(f64::NAN), big_a=>T::from_f64(f64::NAN), big_b=>T::from_f64(f64::NAN), big_c=>T::from_f64(f64::NAN), big_d=>T::from_f64(f64::NAN), beta=>T::from_f64(0.6));
            group!(ancillary, function.starts_with("ancillary_"); n=>T::from_f64(f64::NAN), t=>T::from_f64(f64::NAN), t=>T::ZERO);
            result
        }
    }
    macro_rules! input_checks {
    ($test:ident, $t:ty, $file:literal, $pick:tt; $( $core:ident, $c64:ident, $c32:ident, ($n64:literal,$n32:literal,$errors:literal); [$($shape:tt)*]; )*) => {
        #[test]
        fn $test() {
            let start = Instant::now(); let mut calls = 0;
            let rows = table(include_str!($file));
            $(for fluid in [1.0, 2.0] {
                let function = stringify!($core);
                let row = rows.iter().find(|r| r["function"] == function && r["error"] == "-").unwrap();
                let mut a: Vec<$t> = (1..=7).map(|i| format!("a{i}")).map(|k| row[k.as_str()]).filter(|v| *v != "-").map(number).map(<$t>::from_f64).collect();
                let base = Data::<$t>::new("state", fluid);
                let error = "*";
                let mut run = |d: &Data<$t>, a: &Vec<$t>| { calls += 2; assert!(precision!(@run $pick; $core, $c64, $c32, d, a, error; $($shape)*), "{function}, fluid {fluid}, arguments {a:?}, control {:?}", d.control.want); };
                run(&base, &a);
                for d in base.variants(function) { run(&d, &a); }
                let (input, output) = input_checks!(@pointers $($shape)*);
                for (is_input, position, field) in [(true, 0, input), (false, output, "out")] {
                    let mut d = base.clone(); d.control.null_input = is_input; d.control.null_output = !is_input;
                    let code = 4 + 256 * (position + 1); assert_eq!(rm_helmholtz_error_kind(code), 4);
                    d.control.want = Some(boundary_detail(code, field, "the pointer is null")); run(&d, &a);
                }
                for i in 1..a.len() {
                    if function == "density_pt" && i == 3 { continue; }
                    let old = a[i]; a[i] = <$t>::NAN; run(&base, &a); a[i] = old;
                }
                if function == "density_pt" { for phase in [-1, 3, i32::MAX] {
                    let mut d = base.clone(); d.control.phase = Some(phase);
                    d.control.want = Some(boundary_detail(1025, "phase", "the code is not 0, 1 or 2")); run(&d, &a);
                } }
            })*
            println!("{}: {calls} C check calls, {:?}", stringify!($test), start.elapsed());
        }
    };
    (@pointers model ideal c_ideal) => { ("ideal", 3) };
    (@pointers model residual c_residual) => { ("residual", 3) };
    (@pointers terms $f:ident) => { ("terms", 4) };
    (@pointers ancillary $crit:literal) => { ("terms", 5) };
    (@pointers density) => { ("fluid", 4) };
    (@pointers fluid $($i:literal => $name:literal),*) => { ("fluid", 1 $(+ { let _ = $name; let _ = $i; 1 })*) };
    }
    functions!(input_checks; checks_f64, f64, "../../tests/fixtures/values.tsv", f64;);
    functions!(input_checks; checks_f32, f32, "../../tests/fixtures/values_f32.tsv", f32;);
}
