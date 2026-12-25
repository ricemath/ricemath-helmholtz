//! WebAssembly module with a plain C ABI: one numbered call export for `f64`, one for `f32`.
//!
//! The host writes an `f64` list (`rm_helmholtz_wasm_args`), calls a function by number, and
//! reads an `f64` result list and a C error detail. The module holds no formula; it only
//! decodes the list and calls the core. The wire layout is in `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::CStr;
use core::marker::PhantomData;
use ricemath_helmholtz::flash::{DensityFlash, QualityFlash};
use ricemath_helmholtz::gerg::GergTerm;
use ricemath_helmholtz::mixture::{
    self, Component, DeparturePair, GergPair, LjPair, PureCritical, Reducing,
};
use ricemath_helmholtz::saturation::{Saturation, SaturationSlopes, Vaporization};
use ricemath_helmholtz::uncertain::{Propagated, UncertainError};
use ricemath_helmholtz::water_conductivity::{
    water_conductivity_enhanced_propagate, water_conductivity_propagate,
};
use ricemath_helmholtz::water_melting::{
    melting_pressure_propagate, sublimation_pressure_propagate,
};
use ricemath_helmholtz::water_viscosity::{
    water_viscosity_enhanced_propagate, water_viscosity_propagate,
};
use ricemath_helmholtz::{
    AncillaryTerm, Derivs, Error, Float, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm,
    Phase, PlanckEinstein, PowerTerm, Residual, SaturationP, State, ancillary, critical, density,
    flash, ideal, residual, saturation, saturation_p, state, virial,
};
use ricemath_helmholtz::{
    IceForm, WaterConductivityCritical, melting_pressure, melting_range, sublimation_pressure,
    water_conductivity, water_conductivity_enhanced, water_viscosity, water_viscosity_enhanced,
};
use ricemath_helmholtz_capi::{
    RmHelmholtzErrorDetail, error_code, fault_of, rm_helmholtz_error_kind_name,
    rm_helmholtz_version,
};

/// Status of a call with a wrong argument count, an unknown number or a malformed list.
pub const RM_HELMHOLTZ_WASM_BAD_CALL: i32 = 100;
/// The most values one argument list may hold.
pub const MAX_ARGS: usize = 16_777_216;
/// The number of functions that the C library exports (numbers `0..C_EXPORTS`).
pub const C_EXPORTS: usize = 16;

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 52] = [
    c"alpha0",
    c"alphar",
    c"power_terms",
    c"gauss_terms",
    c"nonanalytic_terms",
    c"ancillary_pressure",
    c"ancillary_liquid_density",
    c"ancillary_vapor_density",
    c"state",
    c"density_pt",
    c"flash_pt",
    c"saturation_t",
    c"saturation_p",
    c"virial_b",
    c"virial_c",
    c"boyle_temperature",
    c"surface_tension",
    c"surface_tension_dt",
    c"ancillary_pressure_dt",
    c"ancillary_liquid_density_dt",
    c"ancillary_vapor_density_dt",
    c"sinh_cosh_terms",
    c"double_exp_terms",
    c"spinodal_densities",
    c"ancillary_temperature",
    c"saturation_p_from_ancillary",
    c"state_derived",
    c"vaporization",
    c"saturation_slopes",
    c"flash_ph",
    c"flash_ps",
    c"flash_tq",
    c"flash_pq",
    c"flash_trho",
    c"virial_b_dt",
    c"joule_thomson_zero_density",
    c"joule_thomson_inversion_zero_density",
    c"critical_point",
    c"saturation_t_from_ancillary",
    c"saturation_t_from_spinodal",
    c"reducing_gerg",
    c"reducing_lj",
    c"mixture_alpha",
    c"departure",
    c"mixture_alpha_departure",
    c"water_viscosity",
    c"water_viscosity_enhanced",
    c"water_conductivity",
    c"water_conductivity_enhanced",
    c"melting_pressure",
    c"melting_range",
    c"sublimation_pressure",
];
/// Input names of each function (for the position in an error code), in list order.
const INPUTS: [&str; 52] = [
    "ideal delta tau",
    "res delta tau",
    "delta tau terms",
    "delta tau terms",
    "delta tau terms",
    "t_crit p_crit t terms",
    "t_crit rho_crit t terms",
    "t_crit rho_crit t terms",
    "fluid t rho",
    "fluid p t phase",
    "fluid p t",
    "fluid t rho_l0 vapor_start",
    "fluid p t0 rho_l0 vapor_start",
    "fluid t",
    "fluid t",
    "fluid t_lo t_hi",
    "t_crit t terms",
    "t_crit t terms",
    "t_crit p_crit t terms",
    "t_crit rho_crit t terms",
    "t_crit rho_crit t terms",
    "tau sinh cosh",
    "delta tau terms",
    "fluid t",
    "t_crit p_crit t_min p terms",
    "fluid t_min p pressure liquid vapor",
    "fluid t rho",
    "fluid t rho_l0 rho_v0",
    "fluid t liquid0 vapor0",
    "fluid p h t_lo t_hi",
    "fluid p s t_lo t_hi",
    "fluid t quality rho_l0 vapor_start",
    "fluid p quality t0 rho_l0 vapor_start",
    "fluid t rho rho_l0 vapor_start",
    "fluid t",
    "fluid t",
    "fluid t_lo t_hi",
    "fluid t0 rho0",
    "fluid t liquid vapor",
    "fluid t",
    "x pure pairs",
    "x pure pairs",
    "x components t_r rho_r delta tau",
    "x pairs delta tau",
    "x components t_r rho_r pairs delta tau",
    "t rho",
    "t rho drho_dp drho_dp_ref",
    "t rho",
    "t rho cp cv viscosity drho_dp drho_dp_ref",
    "ice t",
    "ice",
    "t",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The list or the number is wrong (status 100).
    BadCall(&'static str),
    /// The core returned an error.
    Core(Error),
    /// An uncertain call failed for a reason of its own: deviation, correlation or no output.
    Uncertain(UncertainError),
}
type Id<T> = ([T; 3], Vec<IdealPower<T>>, Vec<PlanckEinstein<T>>);
type Re<T> = (
    Vec<PowerTerm<T>>,
    Vec<GaussTerm<T>>,
    Vec<NonAnalyticTerm<T>>,
);
type Own<T> = ([T; 8], Id<T>, Re<T>);

const BAD_CALL: Fault = Fault::BadCall("the function number is unknown");
const BAD_LIST: Fault = Fault::BadCall("the list has a wrong length or a wrong count");
/// Converts an exact non-negative integer value; `None` for anything else.
fn to_u32(x: f64) -> Option<u32> {
    if !(x >= 0.0 && x <= f64::from(u32::MAX)) || x.fract().abs() > 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (0_u32, u32::MAX);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if f64::from(mid) < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}
/// Reader of the argument list.
struct Rd<'a, T> {
    a: &'a [f64],
    p: PhantomData<T>,
}
impl<T: Float> Rd<'_, T> {
    fn take(&mut self) -> Result<f64, Fault> {
        let (h, rest) = self.a.split_first().ok_or(BAD_LIST)?;
        self.a = rest;
        Ok(*h)
    }
    fn f(&mut self) -> Result<T, Fault> {
        self.take().map(T::from_f64)
    }
    fn u(&mut self) -> Result<u32, Fault> {
        to_u32(self.take()?).ok_or(BAD_LIST)
    }
    fn arr<const N: usize>(&mut self) -> Result<[T; N], Fault> {
        let mut o = [T::ZERO; N];
        for x in &mut o {
            *x = self.f()?;
        }
        Ok(o)
    }
    fn list<X>(
        &mut self,
        n: usize,
        w: usize,
        mut f: impl FnMut(&mut Self) -> Result<X, Fault>,
    ) -> Result<Vec<X>, Fault> {
        if n.checked_mul(w).is_none_or(|m| m > self.a.len()) {
            return Err(BAD_LIST);
        }
        (0..n).map(|_| f(self)).collect()
    }
    fn counted<X>(
        &mut self,
        w: usize,
        f: impl FnMut(&mut Self) -> Result<X, Fault>,
    ) -> Result<Vec<X>, Fault> {
        let n = usize::try_from(self.u()?).map_err(|_| BAD_LIST)?;
        self.list(n, w, f)
    }
    fn rest<X>(
        &mut self,
        w: usize,
        f: impl FnMut(&mut Self) -> Result<X, Fault>,
    ) -> Result<Vec<X>, Fault> {
        if self.a.len() % w != 0 {
            return Err(BAD_LIST);
        }
        self.list(self.a.len() / w, w, f)
    }
    fn ip(&mut self) -> Result<IdealPower<T>, Fault> {
        Ok(IdealPower {
            n: self.f()?,
            t: self.f()?,
        })
    }
    fn pe(&mut self) -> Result<PlanckEinstein<T>, Fault> {
        Ok(PlanckEinstein {
            v: self.f()?,
            theta: self.f()?,
        })
    }
    fn at(&mut self) -> Result<AncillaryTerm<T>, Fault> {
        Ok(AncillaryTerm {
            n: self.f()?,
            t: self.f()?,
        })
    }
    fn pw(&mut self) -> Result<PowerTerm<T>, Fault> {
        Ok(PowerTerm {
            n: self.f()?,
            d: self.u()?,
            t: self.f()?,
            l: self.u()?,
            gamma: self.f()?,
        })
    }
    fn ga(&mut self) -> Result<GaussTerm<T>, Fault> {
        Ok(GaussTerm {
            n: self.f()?,
            d: self.u()?,
            t: self.f()?,
            eta: self.f()?,
            beta: self.f()?,
            gamma: self.f()?,
            epsilon: self.f()?,
        })
    }
    fn na(&mut self) -> Result<NonAnalyticTerm<T>, Fault> {
        let [n, a, b, beta, big_a, big_b, big_c, big_d] = self.arr()?;
        Ok(NonAnalyticTerm {
            n,
            a,
            b,
            beta,
            big_a,
            big_b,
            big_c,
            big_d,
        })
    }
    fn de(&mut self) -> Result<residual::DoubleExpTerm<T>, Fault> {
        Ok(residual::DoubleExpTerm {
            n: self.f()?,
            d: self.u()?,
            t: self.f()?,
            ld: self.u()?,
            gd: self.f()?,
            lt: self.u()?,
            gt: self.f()?,
        })
    }
    fn ideal(&mut self) -> Result<Id<T>, Fault> {
        let a = self.arr()?;
        let (np, nl) = (self.u()?, self.u()?);
        let power = self.list(usize::try_from(np).map_err(|_| BAD_LIST)?, 2, Self::ip)?;
        let planck = self.list(usize::try_from(nl).map_err(|_| BAD_LIST)?, 2, Self::pe)?;
        Ok((a, power, planck))
    }
    fn residual(&mut self) -> Result<Re<T>, Fault> {
        let n = [self.u()?, self.u()?, self.u()?].map(|k| usize::try_from(k).map_err(|_| BAD_LIST));
        let [p, g, a] = n;
        Ok((
            self.list(p?, 5, Self::pw)?,
            self.list(g?, 7, Self::ga)?,
            self.list(a?, 8, Self::na)?,
        ))
    }
    fn fluid(&mut self) -> Result<Own<T>, Fault> {
        Ok((self.arr()?, self.ideal()?, self.residual()?))
    }
    fn phase(&mut self) -> Result<Phase, Fault> {
        match self.u()? {
            0 => Ok(Phase::Liquid),
            1 => Ok(Phase::Vapor),
            2 => Ok(Phase::Stable),
            _ => Err(Fault::BadCall("the phase is not 0, 1 or 2")),
        }
    }
    fn end(&self) -> Result<(), Fault> {
        if self.a.is_empty() {
            Ok(())
        } else {
            Err(BAD_LIST)
        }
    }
}
fn ideal_of<T: Float>(i: &Id<T>) -> Ideal<'_, T> {
    let [a1, a2, c] = i.0;
    Ideal {
        a1,
        a2,
        c,
        power: &i.1,
        planck: &i.2,
    }
}
fn res_of<T>(r: &Re<T>) -> Residual<'_, T> {
    Residual {
        power: &r.0,
        gauss: &r.1,
        nonanalytic: &r.2,
    }
}
fn fluid_of<T: Float>(o: &Own<T>) -> Fluid<'_, T> {
    let [
        t_red,
        rho_red,
        r,
        molar_mass,
        t_crit,
        p_crit,
        rho_crit,
        rho_max,
    ] = o.0;
    Fluid {
        t_red,
        rho_red,
        r,
        molar_mass,
        t_crit,
        p_crit,
        rho_crit,
        rho_max,
        ideal: ideal_of(&o.1),
        residual: res_of(&o.2),
    }
}
fn put<T: Float>(o: &mut Vec<f64>, v: &[T]) {
    o.extend(v.iter().map(|&x| x.to_f64()));
}
fn dv<T: Float>(o: &mut Vec<f64>, d: Derivs<T>) {
    put(o, &[d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt]);
}
fn sv<T: Float>(o: &mut Vec<f64>, s: State<T>) {
    put(
        o,
        &[
            s.p, s.z, s.u, s.h, s.s, s.a, s.g, s.cv, s.cp, s.w, s.dp_drho, s.dp_dt, s.ln_phi,
        ],
    );
}
fn sa<T: Float>(o: &mut Vec<f64>, s: Saturation<T>) {
    put(o, &[s.p, s.rho_l, s.rho_v]);
    o.push(f64::from(s.iterations));
}
fn sp<T: Float>(o: &mut Vec<f64>, s: SaturationP<T>) {
    put(o, &[s.t, s.rho_l, s.rho_v]);
    o.push(f64::from(s.iterations));
}
fn vp<T: Float>(o: &mut Vec<f64>, v: Vaporization<T>) {
    sa(o, v.sat);
    put(o, &[v.dh, v.ds, v.dp_dt]);
}
fn qf<T: Float>(o: &mut Vec<f64>, q: QualityFlash<T>) {
    put(o, &[q.t, q.p, q.rho_l, q.rho_v, q.rho, q.u, q.h, q.s]);
}
fn one<T: Float>(o: &mut Vec<f64>, v: Result<T, Error>) -> Result<(), Fault> {
    put(o, &[v.map_err(Fault::Core)?]);
    Ok(())
}
fn px<T: Float>(o: &mut Vec<f64>, v: flash::PxFlash<T>) {
    put(o, &[v.t, v.rho, v.quality.unwrap_or(T::from_f64(f64::NAN))]);
}
/// Reads a fluid `$f` (owned by `$o`), then scalars.
macro_rules! fs {
    ($rd:ident, $o:ident, $f:ident, [$($v:ident),*]) => {
        let $o = $rd.fluid()?;
        let $f = fluid_of(&$o);
        let [$($v),*] = $rd.arr()?;
    };
}
/// Reads three scalars and an ancillary term list, then calls `$f`.
macro_rules! anc {
    ($rd:ident, $out:ident, $f:path) => {{
        let [a, b, t] = $rd.arr()?;
        let x = $rd.rest(2, Rd::at)?;
        one($out, $f(&x, a, b, t))?;
    }};
}

fn g0<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        0 => {
            let i = rd.ideal()?;
            let [d, t] = rd.arr()?;
            dv(
                out,
                ideal::alpha0(&ideal_of(&i), d, t).map_err(Fault::Core)?,
            );
        }
        1 => {
            let r = rd.residual()?;
            let [d, t] = rd.arr()?;
            dv(
                out,
                residual::alphar(&res_of(&r), d, t).map_err(Fault::Core)?,
            );
        }
        2 => {
            let [d, t] = rd.arr()?;
            let x = rd.rest(5, Rd::pw)?;
            dv(out, residual::power_terms(&x, d, t).map_err(Fault::Core)?);
        }
        3 => {
            let [d, t] = rd.arr()?;
            let x = rd.rest(7, Rd::ga)?;
            dv(out, residual::gauss_terms(&x, d, t).map_err(Fault::Core)?);
        }
        4 => {
            let [d, t] = rd.arr()?;
            let x = rd.rest(8, Rd::na)?;
            dv(
                out,
                residual::nonanalytic_terms(&x, d, t).map_err(Fault::Core)?,
            );
        }
        5 => anc!(rd, out, ancillary::ancillary_pressure),
        6 => anc!(rd, out, ancillary::ancillary_liquid_density),
        7 => anc!(rd, out, ancillary::ancillary_vapor_density),
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
fn g1<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        8 => {
            fs!(rd, o, f, [t, r]);
            sv(out, state(&f, t, r).map_err(Fault::Core)?);
        }
        9 => {
            let o = rd.fluid()?;
            let [p, t] = rd.arr()?;
            let ph = rd.phase()?;
            one(out, density::density_pt(&fluid_of(&o), p, t, ph))?;
        }
        10 => {
            fs!(rd, o, f, [p, t]);
            let x = flash::flash_pt(&f, p, t).map_err(Fault::Core)?;
            let phase = match x.phase {
                flash::FlashPhase::Liquid => 0.0,
                flash::FlashPhase::Vapor => 1.0,
                _ => 2.0,
            };
            out.push(phase);
            put(out, &[x.rho]);
            sv(out, x.state);
        }
        11 => {
            fs!(rd, o, f, [t, l, v]);
            sa(
                out,
                saturation::saturation_t(&f, t, l, v).map_err(Fault::Core)?,
            );
        }
        12 => {
            fs!(rd, o, f, [p, t0, l, v]);
            sp(out, saturation_p(&f, p, t0, l, v).map_err(Fault::Core)?);
        }
        13 => {
            fs!(rd, o, f, [t]);
            one(out, virial::virial_b(&f, t))?;
        }
        14 => {
            fs!(rd, o, f, [t]);
            one(out, virial::virial_c(&f, t))?;
        }
        15 => {
            fs!(rd, o, f, [lo, hi]);
            one(out, virial::boyle_temperature(&f, lo, hi))?;
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
fn g2<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        16 | 17 => {
            let [tc, t] = rd.arr()?;
            let x = rd.rest(2, Rd::at)?;
            let f = if k == 16 {
                ancillary::surface_tension
            } else {
                ancillary::surface_tension_dt
            };
            one(out, f(&x, tc, t))?;
        }
        18 => anc!(rd, out, ancillary::ancillary_pressure_dt),
        19 => anc!(rd, out, ancillary::ancillary_liquid_density_dt),
        20 => anc!(rd, out, ancillary::ancillary_vapor_density_dt),
        21 => {
            let [tau] = rd.arr()?;
            let s = rd.counted(2, Rd::pe)?;
            let c = rd.rest(2, Rd::pe)?;
            dv(
                out,
                ideal::sinh_cosh_terms(&s, &c, tau).map_err(Fault::Core)?,
            );
        }
        22 => {
            let [d, t] = rd.arr()?;
            let x = rd.rest(7, Rd::de)?;
            dv(
                out,
                residual::double_exp_terms(&x, d, t).map_err(Fault::Core)?,
            );
        }
        23 => {
            fs!(rd, o, f, [t]);
            put(
                out,
                &density::spinodal_densities(&f, t).map_err(Fault::Core)?,
            );
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
fn g3<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        24 => {
            let [tc, pc, tm, p] = rd.arr()?;
            let x = rd.rest(2, Rd::at)?;
            one(out, saturation_p::ancillary_temperature(&x, tc, pc, tm, p))?;
        }
        25 => {
            fs!(rd, o, f, [tm, p]);
            let a = rd.counted(2, Rd::at)?;
            let b = rd.counted(2, Rd::at)?;
            let c = rd.rest(2, Rd::at)?;
            sp(
                out,
                saturation_p::saturation_p_from_ancillary(&f, &a, &b, &c, tm, p)
                    .map_err(Fault::Core)?,
            );
        }
        26 => {
            fs!(rd, o, f, [t, r]);
            let d = state::state_derived(&f, t, r).map_err(Fault::Core)?;
            put(
                out,
                &[
                    d.kappa_t,
                    d.alpha_p,
                    d.mu_jt,
                    d.kappa_s,
                    d.gamma,
                    d.kappa_isentropic,
                ],
            );
        }
        27 => {
            fs!(rd, o, f, [t, l, v]);
            vp(
                out,
                saturation::vaporization(&f, t, l, v).map_err(Fault::Core)?,
            );
        }
        28 => {
            fs!(rd, o, f, [t, l, v]);
            let s: SaturationSlopes<T> =
                saturation::saturation_slopes(&f, t, l, v).map_err(Fault::Core)?;
            vp(out, s.vap);
            put(
                out,
                &[
                    s.drho_l_dt,
                    s.drho_v_dt,
                    s.dh_l_dt,
                    s.dh_v_dt,
                    s.c_sat_l,
                    s.c_sat_v,
                ],
            );
        }
        29 | 30 => {
            fs!(rd, o, f, [p, x, lo, hi]);
            let g = if k == 29 {
                flash::flash_ph
            } else {
                flash::flash_ps
            };
            px(out, g(&f, p, x, lo, hi).map_err(Fault::Core)?);
        }
        31 => {
            fs!(rd, o, f, [t, q, l, v]);
            qf(out, flash::flash_tq(&f, t, q, l, v).map_err(Fault::Core)?);
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
fn g5<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        37 => {
            fs!(rd, o, f, [t0, r0]);
            let c = critical::critical_point(&f, t0, r0).map_err(Fault::Core)?;
            put(out, &[c.t, c.rho, c.p]);
            out.push(f64::from(c.iterations));
        }
        38 => {
            fs!(rd, o, f, [t]);
            let l = rd.counted(2, Rd::at)?;
            let v = rd.rest(2, Rd::at)?;
            sa(
                out,
                critical::saturation_t_from_ancillary(&f, &l, &v, t).map_err(Fault::Core)?,
            );
        }
        39 => {
            fs!(rd, o, f, [t]);
            sa(
                out,
                critical::saturation_t_from_spinodal(&f, t).map_err(Fault::Core)?,
            );
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
fn g4<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        32 => {
            fs!(rd, o, f, [p, q, t0, l, v]);
            qf(
                out,
                flash::flash_pq(&f, p, q, t0, l, v).map_err(Fault::Core)?,
            );
        }
        33 => {
            fs!(rd, o, f, [t, r, l, v]);
            match flash::flash_trho(&f, t, r, l, v).map_err(Fault::Core)? {
                DensityFlash::Single(s) => {
                    out.push(0.0);
                    sv(out, s);
                }
                DensityFlash::TwoPhase { quality, flash } => {
                    out.push(1.0);
                    put(out, &[quality]);
                    qf(out, flash);
                }
                _ => return Err(BAD_CALL),
            }
        }
        34 => {
            fs!(rd, o, f, [t]);
            one(out, virial::virial_b_dt(&f, t))?;
        }
        35 => {
            fs!(rd, o, f, [t]);
            one(out, virial::joule_thomson_zero_density(&f, t))?;
        }
        36 => {
            fs!(rd, o, f, [lo, hi]);
            one(
                out,
                virial::joule_thomson_inversion_zero_density(&f, lo, hi),
            )?;
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}

type Comp<T> = (PureCritical<T>, Id<T>, Re<T>);
type Pair<T> = (T, Vec<PowerTerm<T>>, Vec<GergTerm<T>>);
impl<T: Float> Rd<'_, T> {
    fn pc(&mut self) -> Result<PureCritical<T>, Fault> {
        Ok(PureCritical {
            t_c: self.f()?,
            rho_c: self.f()?,
        })
    }
    fn gp(&mut self) -> Result<GergPair<T>, Fault> {
        let [beta_t, gamma_t, beta_v, gamma_v] = self.arr()?;
        Ok(GergPair {
            beta_t,
            gamma_t,
            beta_v,
            gamma_v,
        })
    }
    fn lp(&mut self) -> Result<LjPair<T>, Fault> {
        Ok(LjPair {
            zeta_t: self.f()?,
            zeta_v: self.f()?,
        })
    }
    fn gt(&mut self) -> Result<GergTerm<T>, Fault> {
        Ok(GergTerm {
            n: self.f()?,
            d: self.u()?,
            t: self.f()?,
            eta: self.f()?,
            epsilon: self.f()?,
            beta: self.f()?,
            gamma: self.f()?,
        })
    }
    fn comp(&mut self) -> Result<Comp<T>, Fault> {
        Ok((self.pc()?, self.ideal()?, self.residual()?))
    }
    fn pair(&mut self) -> Result<Pair<T>, Fault> {
        let f = self.f()?;
        let (np, ng) = (self.u()?, self.u()?);
        let power = self.list(usize::try_from(np).map_err(|_| BAD_LIST)?, 5, Self::pw)?;
        let gerg = self.list(usize::try_from(ng).map_err(|_| BAD_LIST)?, 7, Self::gt)?;
        Ok((f, power, gerg))
    }
}
fn comps_of<T: Float>(c: &[Comp<T>]) -> Vec<Component<'_, T>> {
    c.iter()
        .map(|c| Component {
            critical: c.0,
            ideal: ideal_of(&c.1),
            residual: res_of(&c.2),
        })
        .collect()
}
fn pairs_of<T: Float>(p: &[Pair<T>]) -> Vec<DeparturePair<'_, T>> {
    p.iter()
        .map(|p| DeparturePair {
            f: p.0,
            power: &p.1,
            gerg: &p.2,
        })
        .collect()
}
fn g6<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    if !(40..=44).contains(&k) {
        return Err(BAD_CALL);
    }
    let x = rd.counted(1, Rd::f)?;
    let (mut a, mut b) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
    match k {
        40 | 41 => {
            let pure = rd.counted(2, Rd::pc)?;
            let r = if k == 40 {
                let pairs = rd.counted(4, Rd::gp)?;
                rd.end()?;
                mixture::reducing_gerg(&x, &pure, &pairs, &mut a, &mut b)
            } else {
                let pairs = rd.counted(2, Rd::lp)?;
                rd.end()?;
                mixture::reducing_lj(&x, &pure, &pairs, &mut a, &mut b)
            }
            .map_err(Fault::Core)?;
            put(out, &[r.t_r, r.rho_r]);
            put(out, &a);
            put(out, &b);
        }
        43 => {
            let pairs = rd.counted(3, Rd::pair)?;
            let [delta, tau] = rd.arr()?;
            let d = mixture::departure(&x, &pairs_of(&pairs), delta, tau, &mut a)
                .map_err(Fault::Core)?;
            dv(out, d);
            put(out, &a);
        }
        _ => {
            // a component has at least its critical point, ideal head and residual counts
            let comps = rd.counted(10, Rd::comp)?;
            let [t_r, rho_r] = rd.arr()?;
            let r = Reducing { t_r, rho_r };
            let pairs = if k == 44 {
                Some(rd.counted(3, Rd::pair)?)
            } else {
                None
            };
            let [delta, tau] = rd.arr()?;
            let c = comps_of(&comps);
            let m = match &pairs {
                None => mixture::mixture_alpha(&x, &c, r, delta, tau, &mut a, &mut b),
                Some(p) => mixture::mixture_alpha_departure(
                    &x,
                    &c,
                    r,
                    &pairs_of(p),
                    delta,
                    tau,
                    &mut a,
                    &mut b,
                ),
            }
            .map_err(Fault::Core)?;
            dv(out, m.ideal);
            dv(out, m.residual);
            put(out, &a);
            put(out, &b);
        }
    }
    Ok(())
}

/// The water functions (numbers 45 to 51): transport correlations and the melting curves.
fn g7<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        45 => {
            let [t, rho] = rd.arr()?;
            one(out, water_viscosity(t, rho))?;
        }
        46 => {
            let [t, rho, d, dr] = rd.arr()?;
            one(out, water_viscosity_enhanced(t, rho, d, dr))?;
        }
        47 => {
            let [t, rho] = rd.arr()?;
            one(out, water_conductivity(t, rho))?;
        }
        48 => {
            let [t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref] = rd.arr()?;
            let c = WaterConductivityCritical {
                cp,
                cv,
                viscosity,
                drho_dp,
                drho_dp_ref,
            };
            one(out, water_conductivity_enhanced(t, rho, &c))?;
        }
        49 => {
            let ice = ice_of(rd.take()?)?;
            let t = rd.f()?;
            one(out, melting_pressure(ice, t))?;
        }
        50 => {
            let (lo, hi) = melting_range::<T>(ice_of(rd.take()?)?);
            put(out, &[lo, hi]);
        }
        51 => {
            let t = rd.f()?;
            one(out, sublimation_pressure(t))?;
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
}
/// The ice form of the C library number: 0 Ih, 1 III, 2 V, 3 VI, 4 VII.
fn ice_of(x: f64) -> Result<IceForm, Fault> {
    match to_u32(x) {
        Some(0) => Ok(IceForm::Ih),
        Some(1) => Ok(IceForm::III),
        Some(2) => Ok(IceForm::V),
        Some(3) => Ok(IceForm::VI),
        Some(4) => Ok(IceForm::VII),
        _ => Err(Fault::Core(Error::InvalidInput {
            name: "ice",
            reason: "must be 0 (Ih), 1 (III), 2 (V), 3 (VI), or 4 (VII)",
        })),
    }
}

/// Calls function number `function` with the list `args`; the result list goes to `out`.
///
/// On any error `out` is empty.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above [`MAX_ARGS`];
/// [`Fault::Core`] for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_ARGS {
        return Err(Fault::BadCall("the list is too long"));
    }
    let mut rd = Rd::<T> {
        a: args,
        p: PhantomData,
    };
    let r = match function {
        0..=7 => g0(function, &mut rd, out),
        8..=15 => g1(function, &mut rd, out),
        16..=23 => g2(function, &mut rd, out),
        24..=31 => g3(function, &mut rd, out),
        32..=36 => g4(function, &mut rd, out),
        37..=39 => g5(function, &mut rd, out),
        45..=51 => g7(function, &mut rd, out),
        _ => g6(function, &mut rd, out),
    }
    .and_then(|()| rd.end());
    if r.is_err() {
        out.clear();
    }
    r
}

/// Status of a negative, infinite or NaN standard deviation in a measured call.
pub const RM_HELMHOLTZ_WASM_BAD_STD_DEV: i32 = 7;
/// Status of a measured call whose only output is unavailable.
pub const RM_HELMHOLTZ_WASM_UNAVAILABLE: i32 = 9;

/// The functions that accept a measured `t`: the ancillary and surface tension calls.
const MEASURED: [u32; 14] = [5, 6, 7, 16, 17, 18, 19, 20, 45, 46, 47, 48, 49, 51];

/// Measured form: `args[0]` is the standard deviation of `t`, the rest is the plain list of
/// function `function`. The result list is value, standard deviation, near-limit flag (0 or 1)
/// and the gradient with respect to `t`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong list or a function with no measured form; [`Fault::Core`] for a
/// plain error; [`Fault::Uncertain`] for a bad deviation or an unavailable output.
pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let r = call_u_run::<T>(function, args, out);
    if r.is_err() {
        out.clear();
    }
    r
}

fn call_u_run<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_ARGS {
        return Err(Fault::BadCall("the list is too long"));
    }
    if !MEASURED.contains(&function) {
        return Err(Fault::BadCall("the function has no measured form"));
    }
    let (u, plain) = args.split_first().ok_or(BAD_LIST)?;
    let mut rd = Rd::<T> {
        a: plain,
        p: PhantomData,
    };
    if function >= 45 {
        return water_u(function, *u, &mut rd, out);
    }
    let (tc, crit, t) = if matches!(function, 16 | 17) {
        let [tc, t] = rd.arr()?;
        (tc, T::from_f64(1.0), t)
    } else {
        rd.arr::<3>().map(|[a, b, t]| (a, b, t))?
    };
    let x = rd.rest(2, Rd::at)?;
    rd.end()?;
    let wide: Vec<AncillaryTerm<f64>> = x
        .iter()
        .map(|a| AncillaryTerm {
            n: a.n.to_f64(),
            t: a.t.to_f64(),
        })
        .collect();
    let (tw, cw, pw) = (tc.to_f64(), crit.to_f64(), [t.to_f64()]);
    let sd = [*u];
    let (p, plain_value) = match function {
        5 => (
            ancillary::ancillary_pressure_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_pressure(&x, tc, crit, t),
        ),
        6 => (
            ancillary::ancillary_liquid_density_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_liquid_density(&x, tc, crit, t),
        ),
        7 => (
            ancillary::ancillary_vapor_density_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_vapor_density(&x, tc, crit, t),
        ),
        16 => (
            ancillary::surface_tension_propagate(&wide, tw, pw, sd, None),
            ancillary::surface_tension(&x, tc, t),
        ),
        17 => (
            ancillary::surface_tension_dt_propagate(&wide, tw, pw, sd, None),
            ancillary::surface_tension_dt(&x, tc, t),
        ),
        18 => (
            ancillary::ancillary_pressure_dt_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_pressure_dt(&x, tc, crit, t),
        ),
        19 => (
            ancillary::ancillary_liquid_density_dt_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_liquid_density_dt(&x, tc, crit, t),
        ),
        _ => (
            ancillary::ancillary_vapor_density_dt_propagate(&wide, tw, cw, pw, sd, None),
            ancillary::ancillary_vapor_density_dt(&x, tc, crit, t),
        ),
    };
    let r = p.map_err(|e| match e {
        UncertainError::Plain(c) => Fault::Core(c),
        other => Fault::Uncertain(other),
    })?;
    let value = plain_value.map_err(Fault::Core)?;
    out.extend([
        value.to_f64(),
        r.output.std_dev,
        if r.output.warning.is_some() { 1.0 } else { 0.0 },
        r.gradient[0],
    ]);
    Ok(())
}

/// Writes value, deviation, warning flag and the slope with respect to `t` of a measured water call.
fn water_finish<T: Float, const N: usize>(
    value: Result<T, Error>,
    p: Result<Propagated<f64, N>, UncertainError>,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let r = p.map_err(|e| match e {
        UncertainError::Plain(c) => Fault::Core(c),
        other => Fault::Uncertain(other),
    })?;
    let v = value.map_err(Fault::Core)?;
    out.extend([
        v.to_f64(),
        r.output.std_dev,
        if r.output.warning.is_some() { 1.0 } else { 0.0 },
        r.gradient.first().copied().unwrap_or(0.0),
    ]);
    Ok(())
}

/// Measured form of the water functions 45 to 49 and 51: only `t` has the deviation `u`; every
/// other input is exact. The slope in the result is the slope with respect to `t`.
fn water_u<T: Float>(
    function: u32,
    u: f64,
    rd: &mut Rd<'_, T>,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    match function {
        45 => {
            let [t, rho] = rd.arr()?;
            rd.end()?;
            let p = water_viscosity_propagate([t.to_f64(), rho.to_f64()], [u, 0.0], None);
            water_finish(water_viscosity(t, rho), p, out)
        }
        46 => {
            let [t, rho, d, dr] = rd.arr()?;
            rd.end()?;
            let x = [t.to_f64(), rho.to_f64(), d.to_f64(), dr.to_f64()];
            let p = water_viscosity_enhanced_propagate(x, [u, 0.0, 0.0, 0.0], None);
            water_finish(water_viscosity_enhanced(t, rho, d, dr), p, out)
        }
        47 => {
            let [t, rho] = rd.arr()?;
            rd.end()?;
            let p = water_conductivity_propagate([t.to_f64(), rho.to_f64()], [u, 0.0], None);
            water_finish(water_conductivity(t, rho), p, out)
        }
        48 => {
            let [t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref] = rd.arr()?;
            rd.end()?;
            let c = WaterConductivityCritical {
                cp,
                cv,
                viscosity,
                drho_dp,
                drho_dp_ref,
            };
            let x = [
                t.to_f64(),
                rho.to_f64(),
                cp.to_f64(),
                cv.to_f64(),
                viscosity.to_f64(),
                drho_dp.to_f64(),
                drho_dp_ref.to_f64(),
            ];
            let p =
                water_conductivity_enhanced_propagate(x, [u, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], None);
            water_finish(water_conductivity_enhanced(t, rho, &c), p, out)
        }
        49 => {
            let ice = ice_of(rd.take()?)?;
            let t = rd.f()?;
            rd.end()?;
            let p = melting_pressure_propagate(ice, [t.to_f64()], [u], None);
            water_finish(melting_pressure(ice, t), p, out)
        }
        _ => {
            let t = rd.f()?;
            rd.end()?;
            let p = sublimation_pressure_propagate([t.to_f64()], [u], None);
            water_finish(sublimation_pressure(t), p, out)
        }
    }
}

struct Slot {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmHelmholtzErrorDetail,
}
fn blank() -> RmHelmholtzErrorDetail {
    fault_of(&Error::NoValue { reason: "" }, &[]).detail()
}
thread_local! {
    static SLOT: RefCell<Slot> = RefCell::new(Slot { args: Vec::new(), out: Vec::new(), detail: blank() });
}
fn addr<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    run_with(function, call::<T>)
}
/// Sets a detail record with a code, an input field and a reason.
fn custom_detail(code: i32, field: &str, reason: &'static str) -> RmHelmholtzErrorDetail {
    let mut d = fault_of(&Error::NoValue { reason }, &[]).detail();
    d.code = code;
    d.field = [0; 32];
    for (dst, b) in d.field.iter_mut().zip(field.bytes().take(31)) {
        *dst = core::ffi::c_char::from_ne_bytes([b]);
    }
    d
}
fn run_with(function: u32, f: impl FnOnce(u32, &[f64], &mut Vec<f64>) -> Result<(), Fault>) -> i32 {
    SLOT.with(|s| {
        let Ok(mut g) = s.try_borrow_mut() else {
            return RM_HELMHOLTZ_WASM_BAD_CALL;
        };
        let Slot { args, out, detail } = &mut *g;
        match f(function, args, out) {
            Ok(()) => {
                *detail = blank();
                detail.code = 0;
                0
            }
            Err(Fault::BadCall(why)) => {
                *detail = fault_of(&Error::NoValue { reason: why }, &[]).detail();
                detail.code = RM_HELMHOLTZ_WASM_BAD_CALL;
                RM_HELMHOLTZ_WASM_BAD_CALL
            }
            Err(Fault::Uncertain(e)) => {
                let (code, field, reason) = match e {
                    UncertainError::BadStdDev { .. } => (
                        RM_HELMHOLTZ_WASM_BAD_STD_DEV,
                        "std_dev",
                        "std_dev is negative, infinite or NaN",
                    ),
                    UncertainError::Unavailable(u) => (RM_HELMHOLTZ_WASM_UNAVAILABLE, "", u.reason),
                    _ => (8, "correlation", "the correlation table is not valid"),
                };
                *detail = custom_detail(code, field, reason);
                code
            }
            Err(Fault::Core(e)) => {
                let names: Vec<&str> = usize::try_from(function)
                    .ok()
                    .and_then(|k| INPUTS.get(k))
                    .map_or(Vec::new(), |s| s.split(' ').collect());
                *detail = fault_of(&e, &names).detail();
                error_code(&e, &names)
            }
        }
    })
}
/// Sizes the argument list to `count` values and returns the address of its first value;
/// 0 if `count` is above [`MAX_ARGS`].
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_args(count: u32) -> u32 {
    SLOT.with(|s| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        let Ok(mut g) = s.try_borrow_mut() else {
            return 0;
        };
        if n > MAX_ARGS {
            return 0;
        }
        g.args.clear();
        g.args.resize(n, 0.0);
        addr(g.args.as_ptr())
    })
}
/// Calls function `function` with `f64` arguments; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Calls function `function` with each argument rounded to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Measured form with `f64` arguments: the list is the standard deviation of `t`, then the
/// plain list. Returns the status; the result is value, deviation, warning flag, gradient.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_call_u(function: u32) -> i32 {
    run_with(function, call_u::<f64>)
}
/// Measured form with each argument rounded to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_call_u_f32(function: u32) -> i32 {
    run_with(function, call_u::<f32>)
}
/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_result_ptr() -> u32 {
    SLOT.with(|s| s.try_borrow().map_or(0, |g| addr(g.out.as_ptr())))
}
/// Number of `f64` values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_result_len() -> u32 {
    SLOT.with(|s| {
        s.try_borrow()
            .map_or(0, |g| u32::try_from(g.out.len()).unwrap_or(0))
    })
}
/// Address of the C error detail record of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_error_ptr() -> u32 {
    SLOT.with(|s| {
        s.try_borrow()
            .map_or(0, |g| addr(core::ptr::from_ref(&g.detail)))
    })
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of function `function`; 0 if unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|k| FUNCTION_NAMES.get(k))
        .map_or(0, |c| addr(c.as_ptr()))
}
/// Address of the NUL-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_status_name(status: i32) -> u32 {
    if status == RM_HELMHOLTZ_WASM_BAD_CALL {
        addr(c"bad_call".as_ptr())
    } else {
        addr(rm_helmholtz_error_kind_name(status))
    }
}
/// Address of the NUL-terminated version text of the core.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_version() -> u32 {
    addr(rm_helmholtz_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Want<'a> = dyn Fn(&mut Vec<f64>) -> Result<(), Error> + 'a;
    const FLUID: [f64; 26] = [
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        0.333_333_333_333_333_3,
        1.0,
        4.0,
        0.0,
        0.0,
        1.5,
        0.0,
        0.0,
        2.0,
        0.0,
        0.0,
        -1.0,
        1.0,
        1.0,
        0.0,
        0.0,
        0.166_666_666_666_666_66,
        2.0,
        0.0,
        0.0,
        0.0,
    ];
    /// The same fluid with a repulsive term, so that the second virial coefficient has a root.
    const FLUID2: [f64; 31] = [
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        0.333_333_333_333_333_3,
        1.0,
        4.0,
        0.0,
        0.0,
        1.5,
        0.0,
        0.0,
        3.0,
        0.0,
        0.0,
        -1.0,
        1.0,
        1.0,
        0.0,
        0.0,
        0.5,
        1.0,
        0.0,
        0.0,
        0.0,
        0.166_666_666_666_666_66,
        2.0,
        0.0,
        0.0,
        0.0,
    ];
    fn cat(parts: &[&[f64]]) -> Vec<f64> {
        parts.concat()
    }
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    struct CaseData<T> {
        power: [PowerTerm<T>; 2],
        gauss: [GaussTerm<T>; 1],
        na: [NonAnalyticTerm<T>; 1],
        anc: [AncillaryTerm<T>; 2],
        pl: [PlanckEinstein<T>; 1],
        de: [residual::DoubleExpTerm<T>; 1],
    }
    fn test_power<T: Float>() -> [PowerTerm<T>; 2] {
        let x = T::from_f64;
        [
            PowerTerm {
                n: x(-1.0),
                d: 1,
                t: x(1.0),
                l: 0,
                gamma: x(0.0),
            },
            PowerTerm {
                n: x(1.0 / 6.0),
                d: 2,
                t: x(0.0),
                l: 0,
                gamma: x(0.0),
            },
        ]
    }
    impl<T: Float> CaseData<T> {
        fn new() -> Self {
            let x = T::from_f64;
            let gauss = [GaussTerm {
                n: x(0.1),
                d: 1,
                t: x(1.0),
                eta: x(0.5),
                beta: x(0.5),
                gamma: x(1.0),
                epsilon: x(1.0),
            }];
            let na = [NonAnalyticTerm {
                n: x(0.1),
                a: x(3.0),
                b: x(0.8),
                beta: x(0.3),
                big_a: x(0.3),
                big_b: x(0.2),
                big_c: x(1.0),
                big_d: x(2.0),
            }];
            let anc = [
                AncillaryTerm {
                    n: x(-6.0),
                    t: x(1.0),
                },
                AncillaryTerm {
                    n: x(1.5),
                    t: x(2.0),
                },
            ];
            let pl = [PlanckEinstein {
                v: x(1.0),
                theta: x(2.0),
            }];
            let de = [residual::DoubleExpTerm {
                n: x(0.1),
                d: 1,
                t: x(1.0),
                ld: 1,
                gd: x(0.5),
                lt: 1,
                gt: x(0.5),
            }];
            Self {
                power: test_power(),
                gauss,
                na,
                anc,
                pl,
                de,
            }
        }
        fn fluid(&self) -> Fluid<'_, T> {
            let x = T::from_f64;
            let power = &self.power;
            let id = Ideal {
                a1: x(0.0),
                a2: x(0.0),
                c: x(1.5),
                power: &[],
                planck: &[],
            };
            let rs = Residual {
                power,
                gauss: &[],
                nonanalytic: &[],
            };
            Fluid {
                t_red: x(1.0),
                rho_red: x(1.0),
                r: x(1.0),
                molar_mass: x(1.0),
                t_crit: x(1.0),
                p_crit: x(1.0 / 3.0),
                rho_crit: x(1.0),
                rho_max: x(4.0),
                ideal: id,
                residual: rs,
            }
        }
    }
    macro_rules! c {
        ($check:ident, $args:expr, |$o:ident| $body:expr) => {
            $check($args, &|$o: &mut Vec<f64>| -> Result<(), Error> { $body })
        };
    }
    fn cases_0<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let id = fluid.ideal;
        let rs = fluid.residual;
        let dt = [0.5, 1.1];
        c!(check, cat(&[&[0.0, 0.0, 1.5, 0.0, 0.0], &dt]), |o| {
            dv(o, ideal::alpha0(&id, x(0.5), x(1.1))?);
            Ok(())
        });
        c!(
            check,
            cat(&[
                &[
                    2.0,
                    0.0,
                    0.0,
                    -1.0,
                    1.0,
                    1.0,
                    0.0,
                    0.0,
                    1.0 / 6.0,
                    2.0,
                    0.0,
                    0.0,
                    0.0
                ],
                &dt
            ]),
            |o| {
                dv(o, residual::alphar(&rs, x(0.5), x(1.1))?);
                Ok(())
            }
        );
    }
    fn cases_2<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let power = &data.power;
        let gauss = &data.gauss;
        let dt = [0.5, 1.1];
        c!(
            check,
            cat(&[
                &dt,
                &[-1.0, 1.0, 1.0, 0.0, 0.0, 1.0 / 6.0, 2.0, 0.0, 0.0, 0.0]
            ]),
            |o| {
                dv(o, residual::power_terms(power, x(0.5), x(1.1))?);
                Ok(())
            }
        );
        c!(
            check,
            cat(&[&dt, &[0.1, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0]]),
            |o| {
                dv(o, residual::gauss_terms(gauss, x(0.5), x(1.1))?);
                Ok(())
            }
        );
    }
    fn cases_4<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let na = &data.na;
        let anc = &data.anc;
        let dt = [0.5, 1.1];
        let a3 = [1.0, 1.0 / 3.0, 0.9];
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(
            check,
            cat(&[&dt, &[0.1, 3.0, 0.8, 0.3, 0.3, 0.2, 1.0, 2.0]]),
            |o| {
                dv(o, residual::nonanalytic_terms(na, x(0.5), x(1.1))?);
                Ok(())
            }
        );
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_pressure(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
    }
    fn cases_6<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let anc = &data.anc;
        let a3 = [1.0, 1.0 / 3.0, 0.9];
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_liquid_density(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_vapor_density(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
    }
    fn cases_8<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[1.2, 0.5]), |o| {
            sv(o, state(&fluid, x(1.2), x(0.5))?);
            Ok(())
        });
        c!(check, scal(&[0.2, 0.9, 2.0]), |o| {
            put(
                o,
                &[density::density_pt(&fluid, x(0.2), x(0.9), Phase::Stable)?],
            );
            Ok(())
        });
    }
    fn cases_10<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[0.2, 0.9]), |o| {
            let f = flash::flash_pt(&fluid, x(0.2), x(0.9))?;
            o.push(
                f64::from(u8::from(f.phase != flash::FlashPhase::Liquid))
                    + f64::from(u8::from(f.phase == flash::FlashPhase::Supercritical)),
            );
            put(o, &[f.rho]);
            {
                sv(o, f.state);
                Ok(())
            }
        });
        c!(check, scal(&[0.9, 1.9, 0.3]), |o| {
            sa(o, saturation::saturation_t(&fluid, x(0.9), x(1.9), x(0.3))?);
            Ok(())
        });
    }
    fn cases_12<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[0.2, 0.9, 1.9, 0.3]), |o| {
            sp(o, saturation_p(&fluid, x(0.2), x(0.9), x(1.9), x(0.3))?);
            Ok(())
        });
        c!(check, scal(&[0.9]), |o| {
            put(o, &[virial::virial_b(&fluid, x(0.9))?]);
            Ok(())
        });
    }
    fn cases_14<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let power2 = [
            data.power[0],
            PowerTerm {
                n: x(0.5),
                d: 1,
                t: x(0.0),
                l: 0,
                gamma: x(0.0),
            },
            data.power[1],
        ];
        let fluid2 = Fluid {
            residual: Residual {
                power: &power2,
                gauss: &[],
                nonanalytic: &[],
            },
            ..fluid
        };
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[0.9]), |o| {
            put(o, &[virial::virial_c(&fluid, x(0.9))?]);
            Ok(())
        });
        c!(check, cat(&[&FLUID2, &[0.3, 8.0]]), |o| {
            put(o, &[virial::boyle_temperature(&fluid2, x(0.3), x(8.0))?]);
            Ok(())
        });
    }
    fn cases_16<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let anc = &data.anc;
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(check, cat(&[&[1.0, 0.9], &tail]), |o| {
            put(o, &[ancillary::surface_tension(anc, x(1.0), x(0.9))?]);
            Ok(())
        });
        c!(check, cat(&[&[1.0, 0.9], &tail]), |o| {
            put(o, &[ancillary::surface_tension_dt(anc, x(1.0), x(0.9))?]);
            Ok(())
        });
    }
    fn cases_18<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let anc = &data.anc;
        let a3 = [1.0, 1.0 / 3.0, 0.9];
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_pressure_dt(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_liquid_density_dt(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
    }
    fn cases_20<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let anc = &data.anc;
        let pl = &data.pl;
        let a3 = [1.0, 1.0 / 3.0, 0.9];
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(check, cat(&[&a3, &tail]), |o| {
            put(
                o,
                &[ancillary::ancillary_vapor_density_dt(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.9),
                )?],
            );
            Ok(())
        });
        c!(check, vec![1.1, 1.0, 1.0, 2.0, 1.0, 3.0], |o| {
            dv(
                o,
                ideal::sinh_cosh_terms(
                    pl,
                    &[PlanckEinstein {
                        v: x(1.0),
                        theta: x(3.0),
                    }],
                    x(1.1),
                )?,
            );
            Ok(())
        });
    }
    fn cases_22<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let de = &data.de;
        let fluid = data.fluid();
        let dt = [0.5, 1.1];
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(
            check,
            cat(&[&dt, &[0.1, 1.0, 1.0, 1.0, 0.5, 1.0, 0.5]]),
            |o| {
                dv(o, residual::double_exp_terms(de, x(0.5), x(1.1))?);
                Ok(())
            }
        );
        c!(check, scal(&[0.9]), |o| {
            put(o, &density::spinodal_densities(&fluid, x(0.9))?);
            Ok(())
        });
    }
    fn cases_24<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let anc = &data.anc;
        let fluid = data.fluid();
        let tail = [-6.0, 1.0, 1.5, 2.0];
        c!(check, cat(&[&[1.0, 1.0 / 3.0, 0.5, 0.2], &tail]), |o| {
            put(
                o,
                &[saturation_p::ancillary_temperature(
                    anc,
                    x(1.0),
                    x(1.0 / 3.0),
                    x(0.5),
                    x(0.2),
                )?],
            );
            Ok(())
        });
        c!(
            check,
            cat(&[
                &FLUID,
                &[0.5, 0.2, 2.0],
                &tail,
                &[1.0, 1.7, 0.35],
                &[-3.0, 0.5]
            ]),
            |o| {
                let liquid = [AncillaryTerm {
                    n: x(1.7),
                    t: x(0.35),
                }];
                let vapor = [AncillaryTerm {
                    n: x(-3.0),
                    t: x(0.5),
                }];
                {
                    sp(
                        o,
                        saturation_p::saturation_p_from_ancillary(
                            &fluid,
                            anc,
                            &liquid,
                            &vapor,
                            x(0.5),
                            x(0.2),
                        )?,
                    );
                    Ok(())
                }
            }
        );
    }
    fn cases_26<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[1.2, 0.5]), |o| {
            let d = state::state_derived(&fluid, x(1.2), x(0.5))?;
            {
                put(
                    o,
                    &[
                        d.kappa_t,
                        d.alpha_p,
                        d.mu_jt,
                        d.kappa_s,
                        d.gamma,
                        d.kappa_isentropic,
                    ],
                );
                Ok(())
            }
        });
        c!(check, scal(&[0.9, 1.9, 0.3]), |o| {
            vp(o, saturation::vaporization(&fluid, x(0.9), x(1.9), x(0.3))?);
            Ok(())
        });
    }
    fn cases_28<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let st = state(&fluid, x(1.2), x(0.5)).unwrap();
        let p = st.p.to_f64();
        let h = st.h.to_f64();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[0.9, 1.9, 0.3]), |o| {
            let s = saturation::saturation_slopes(&fluid, x(0.9), x(1.9), x(0.3))?;
            vp(o, s.vap);
            {
                put(
                    o,
                    &[
                        s.drho_l_dt,
                        s.drho_v_dt,
                        s.dh_l_dt,
                        s.dh_v_dt,
                        s.c_sat_l,
                        s.c_sat_v,
                    ],
                );
                Ok(())
            }
        });
        c!(check, scal(&[p, h, 0.8, 3.0]), |o| {
            px(o, flash::flash_ph(&fluid, x(p), x(h), x(0.8), x(3.0))?);
            Ok(())
        });
    }
    fn cases_30<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let st = state(&fluid, x(1.2), x(0.5)).unwrap();
        let p = st.p.to_f64();
        let s = st.s.to_f64();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[p, s, 0.8, 3.0]), |o| {
            px(o, flash::flash_ps(&fluid, x(p), x(s), x(0.8), x(3.0))?);
            Ok(())
        });
        c!(check, scal(&[0.9, 0.5, 1.9, 0.3]), |o| {
            qf(o, flash::flash_tq(&fluid, x(0.9), x(0.5), x(1.9), x(0.3))?);
            Ok(())
        });
    }
    fn cases_32<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let psat = saturation::saturation_t(&fluid, x(0.9), x(1.9), x(0.3))
            .unwrap()
            .p
            .to_f64();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[psat, 0.5, 0.9, 1.9, 0.3]), |o| {
            qf(
                o,
                flash::flash_pq(&fluid, x(psat), x(0.5), x(0.9), x(1.9), x(0.3))?,
            );
            Ok(())
        });
        c!(
            check,
            scal(&[0.9, 1.0, 1.9, 0.3]),
            |o| match flash::flash_trho(&fluid, x(0.9), x(1.0), x(1.9), x(0.3))? {
                DensityFlash::Single(s) => {
                    o.push(0.0);
                    sv(o, s);
                    Ok(())
                }
                DensityFlash::TwoPhase { quality, flash } => {
                    o.push(1.0);
                    put(o, &[quality]);
                    qf(o, flash);
                    Ok(())
                }
                _ => Ok(()),
            }
        );
    }
    fn cases_34<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let scal = |s: &[f64]| cat(&[&FLUID, s]);
        c!(check, scal(&[0.9]), |o| {
            put(o, &[virial::virial_b_dt(&fluid, x(0.9))?]);
            Ok(())
        });
        c!(check, scal(&[0.9]), |o| {
            put(o, &[virial::joule_thomson_zero_density(&fluid, x(0.9))?]);
            Ok(())
        });
    }
    fn cases_36<T: Float>(data: &CaseData<T>, check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let x = T::from_f64;
        let fluid = data.fluid();
        let power2 = [
            data.power[0],
            PowerTerm {
                n: x(0.5),
                d: 1,
                t: x(0.0),
                l: 0,
                gamma: x(0.0),
            },
            data.power[1],
        ];
        let fluid2 = Fluid {
            residual: Residual {
                power: &power2,
                gauss: &[],
                nonanalytic: &[],
            },
            ..fluid
        };
        c!(check, cat(&[&FLUID2, &[0.3, 8.0]]), |o| {
            put(
                o,
                &[virial::joule_thomson_inversion_zero_density(
                    &fluid2,
                    x(0.3),
                    x(8.0),
                )?],
            );
            Ok(())
        });
    }
    /// One valid call per function, in function-number order.
    fn cases<T: Float>(check: &mut impl FnMut(Vec<f64>, &Want<'_>)) {
        let data = CaseData::<T>::new();
        cases_0(&data, check);
        cases_2(&data, check);
        cases_4(&data, check);
        cases_6(&data, check);
        cases_8(&data, check);
        cases_10(&data, check);
        cases_12(&data, check);
        cases_14(&data, check);
        cases_16(&data, check);
        cases_18(&data, check);
        cases_20(&data, check);
        cases_22(&data, check);
        cases_24(&data, check);
        cases_26(&data, check);
        cases_28(&data, check);
        cases_30(&data, check);
        cases_32(&data, check);
        cases_34(&data, check);
        cases_36(&data, check);
    }
    fn each<T: Float>() {
        let mut k = 0_u32;
        cases::<T>(&mut |args, want| {
            let (mut got, mut exp) = (Vec::new(), Vec::new());
            let r = call::<T>(k, &args, &mut got);
            let e = want(&mut exp);
            assert!(e.is_ok(), "the core call of function {k} is not valid");
            assert_eq!(r, Ok(()), "function {k}");
            assert_ne!(got, [0.0; 0]);
            assert_eq!(bits(&got), bits(&exp), "function {k}");
            k += 1;
        });
        // wasm/tests/critical.rs, mixture.rs and water.rs cover the last fifteen functions.
        assert_eq!(usize::try_from(k), Ok(FUNCTION_NAMES.len() - 15));
    }
    #[test]
    fn every_function_gives_the_core_bits_f64() {
        each::<f64>();
    }
    #[test]
    fn every_function_gives_the_core_bits_f32() {
        each::<f32>();
    }
    fn export(function: u32, args: &[f64], f32_form: bool) -> (i32, Vec<f64>, i32) {
        SLOT.with(|s| s.borrow_mut().args = args.to_vec());
        let status = if f32_form {
            rm_helmholtz_wasm_call_f32(function)
        } else {
            rm_helmholtz_wasm_call(function)
        };
        SLOT.with(|s| (status, s.borrow().out.clone(), s.borrow().detail.code))
    }
    #[test]
    fn wrong_count_or_number_gives_100_and_empty_result() {
        let (st, out, code) = export(13, &FLUID, false);
        assert_eq!((st, out.len(), code), (100, 0, 100));
        let (st, out, _) = export(52, &[], true);
        assert_eq!((st, out.len()), (100, 0));
        let long = vec![0.0; MAX_ARGS + 1];
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(13, &long, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(out, [0.0; 0]);
        assert_eq!(
            rm_helmholtz_wasm_status_name(100),
            addr(c"bad_call".as_ptr())
        );
    }
    #[test]
    fn core_error_gives_its_c_code_and_detail_field() {
        let a = cat(&[&FLUID, &[-1.0]]);
        let (st, out, code) = export(13, &a, false);
        assert_eq!(st, 1 + 256 * 2);
        assert_eq!((code, out.len()), (st, 0));
        let (st, _, _) = export(13, &a, true);
        assert_eq!(st, 1 + 256 * 2);
        let d = SLOT.with(|s| s.borrow().detail);
        let field: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        assert_eq!(field, b"t");
        let mut out = Vec::new();
        assert_eq!(
            call::<f64>(2, &[0.5, 1.1, 1.0, 0.0, 1.0, 0.0, 0.0], &mut out)
                .map_err(|f| matches!(f, Fault::Core(_))),
            Err(true)
        );
        assert_eq!(
            call::<f64>(1, &[1.0, 0.0, 0.0, 0.5, 1.1], &mut out),
            Err(Fault::BadCall(
                "the list has a wrong length or a wrong count"
            ))
        );
    }
    #[test]
    fn function_count_matches_the_c_export_lines_and_the_appended_functions() {
        let source = include_str!("../../capi/src/lib.rs");
        let c = source
            .lines()
            .filter(|l| {
                [
                    "export!(",
                    "export_terms!(",
                    "fluid_export!(",
                    "ancillary_export!(",
                ]
                .iter()
                .any(|m| l.starts_with(m))
            })
            .filter(|l| !l.contains("_f32;"))
            .count();
        assert_eq!(c, C_EXPORTS + 11);
        // The last fifteen are the functions of the `critical`, `mixture` and water modules.
        assert_eq!(c + 25, FUNCTION_NAMES.len());
        assert_eq!(INPUTS.len(), FUNCTION_NAMES.len());
        assert_eq!(rm_helmholtz_wasm_function_count(), 52);
    }
}
