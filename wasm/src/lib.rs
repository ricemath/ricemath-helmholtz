//! WebAssembly module with a plain C ABI: one numbered call export for `f64`, one for `f32`.
//!
//! The host writes an `f64` list (`rm_helmholtz_wasm_args`), calls a function by number, and
//! reads an `f64` result list and a C error detail. The module holds no formula; it only
//! decodes the list and calls the core. The wire layout is in `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::CStr;
use core::marker::PhantomData;
use ricemath_helmholtz::flash::{DensityFlash, QualityFlash};
use ricemath_helmholtz::saturation::{Saturation, SaturationSlopes, Vaporization};
use ricemath_helmholtz::{
    AncillaryTerm, Derivs, Error, Float, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm,
    Phase, PlanckEinstein, PowerTerm, Residual, SaturationP, State, ancillary, density, flash,
    ideal, residual, saturation, saturation_p, state, virial,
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
pub const FUNCTION_NAMES: [&CStr; 37] = [
    c"alpha0", c"alphar", c"power_terms", c"gauss_terms", c"nonanalytic_terms",
    c"ancillary_pressure", c"ancillary_liquid_density", c"ancillary_vapor_density", c"state",
    c"density_pt", c"flash_pt", c"saturation_t", c"saturation_p", c"virial_b", c"virial_c",
    c"boyle_temperature", c"surface_tension", c"surface_tension_dt", c"ancillary_pressure_dt",
    c"ancillary_liquid_density_dt", c"ancillary_vapor_density_dt", c"sinh_cosh_terms",
    c"double_exp_terms", c"spinodal_densities", c"ancillary_temperature",
    c"saturation_p_from_ancillary", c"state_derived", c"vaporization", c"saturation_slopes",
    c"flash_ph", c"flash_ps", c"flash_tq", c"flash_pq", c"flash_trho", c"virial_b_dt",
    c"joule_thomson_zero_density", c"joule_thomson_inversion_zero_density",
];
/// Input names of each function (for the position in an error code), in list order.
const INPUTS: [&str; 37] = [
    "ideal delta tau", "res delta tau", "delta tau terms", "delta tau terms", "delta tau terms",
    "t_crit p_crit t terms", "t_crit rho_crit t terms", "t_crit rho_crit t terms", "fluid t rho",
    "fluid p t phase", "fluid p t", "fluid t rho_l0 vapor_start",
    "fluid p t0 rho_l0 vapor_start", "fluid t", "fluid t", "fluid t_lo t_hi", "t_crit t terms",
    "t_crit t terms", "t_crit p_crit t terms", "t_crit rho_crit t terms",
    "t_crit rho_crit t terms", "tau sinh cosh", "delta tau terms", "fluid t",
    "t_crit p_crit t_min p terms", "fluid t_min p pressure liquid vapor", "fluid t rho",
    "fluid t rho_l0 rho_v0", "fluid t liquid0 vapor0", "fluid p h t_lo t_hi",
    "fluid p s t_lo t_hi", "fluid t quality rho_l0 vapor_start",
    "fluid p quality t0 rho_l0 vapor_start", "fluid t rho rho_l0 vapor_start", "fluid t",
    "fluid t", "fluid t_lo t_hi",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The list or the number is wrong (status 100).
    BadCall(&'static str),
    /// The core returned an error.
    Core(Error),
}
type Id<T> = ([T; 3], Vec<IdealPower<T>>, Vec<PlanckEinstein<T>>);
type Re<T> = (Vec<PowerTerm<T>>, Vec<GaussTerm<T>>, Vec<NonAnalyticTerm<T>>);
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
    fn list<X>(&mut self, n: usize, w: usize, mut f: impl FnMut(&mut Self) -> Result<X, Fault>) -> Result<Vec<X>, Fault> {
        if n.checked_mul(w).is_none_or(|m| m > self.a.len()) {
            return Err(BAD_LIST);
        }
        (0..n).map(|_| f(self)).collect()
    }
    fn counted<X>(&mut self, w: usize, f: impl FnMut(&mut Self) -> Result<X, Fault>) -> Result<Vec<X>, Fault> {
        let n = usize::try_from(self.u()?).map_err(|_| BAD_LIST)?;
        self.list(n, w, f)
    }
    fn rest<X>(&mut self, w: usize, f: impl FnMut(&mut Self) -> Result<X, Fault>) -> Result<Vec<X>, Fault> {
        if self.a.len() % w != 0 {
            return Err(BAD_LIST);
        }
        self.list(self.a.len() / w, w, f)
    }
    fn ip(&mut self) -> Result<IdealPower<T>, Fault> {
        Ok(IdealPower { n: self.f()?, t: self.f()? })
    }
    fn pe(&mut self) -> Result<PlanckEinstein<T>, Fault> {
        Ok(PlanckEinstein { v: self.f()?, theta: self.f()? })
    }
    fn at(&mut self) -> Result<AncillaryTerm<T>, Fault> {
        Ok(AncillaryTerm { n: self.f()?, t: self.f()? })
    }
    fn pw(&mut self) -> Result<PowerTerm<T>, Fault> {
        Ok(PowerTerm { n: self.f()?, d: self.u()?, t: self.f()?, l: self.u()?, gamma: self.f()? })
    }
    fn ga(&mut self) -> Result<GaussTerm<T>, Fault> {
        Ok(GaussTerm {
            n: self.f()?, d: self.u()?, t: self.f()?, eta: self.f()?, beta: self.f()?,
            gamma: self.f()?, epsilon: self.f()?,
        })
    }
    fn na(&mut self) -> Result<NonAnalyticTerm<T>, Fault> {
        let [n, a, b, beta, big_a, big_b, big_c, big_d] = self.arr()?;
        Ok(NonAnalyticTerm { n, a, b, beta, big_a, big_b, big_c, big_d })
    }
    fn de(&mut self) -> Result<residual::DoubleExpTerm<T>, Fault> {
        Ok(residual::DoubleExpTerm {
            n: self.f()?, d: self.u()?, t: self.f()?, ld: self.u()?, gd: self.f()?,
            lt: self.u()?, gt: self.f()?,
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
        Ok((self.list(p?, 5, Self::pw)?, self.list(g?, 7, Self::ga)?, self.list(a?, 8, Self::na)?))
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
        if self.a.is_empty() { Ok(()) } else { Err(BAD_LIST) }
    }
}
fn ideal_of<T: Float>(i: &Id<T>) -> Ideal<'_, T> {
    let [a1, a2, c] = i.0;
    Ideal { a1, a2, c, power: &i.1, planck: &i.2 }
}
fn res_of<T>(r: &Re<T>) -> Residual<'_, T> {
    Residual { power: &r.0, gauss: &r.1, nonanalytic: &r.2 }
}
fn fluid_of<T: Float>(o: &Own<T>) -> Fluid<'_, T> {
    let [t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max] = o.0;
    Fluid { t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max, ideal: ideal_of(&o.1), residual: res_of(&o.2) }
}
fn put<T: Float>(o: &mut Vec<f64>, v: &[T]) {
    o.extend(v.iter().map(|&x| x.to_f64()));
}
fn dv<T: Float>(o: &mut Vec<f64>, d: Derivs<T>) {
    put(o, &[d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt]);
}
fn sv<T: Float>(o: &mut Vec<f64>, s: State<T>) {
    put(o, &[s.p, s.z, s.u, s.h, s.s, s.a, s.g, s.cv, s.cp, s.w, s.dp_drho, s.dp_dt, s.ln_phi]);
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
            dv(out, ideal::alpha0(&ideal_of(&i), d, t).map_err(Fault::Core)?);
        }
        1 => {
            let r = rd.residual()?;
            let [d, t] = rd.arr()?;
            dv(out, residual::alphar(&res_of(&r), d, t).map_err(Fault::Core)?);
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
            dv(out, residual::nonanalytic_terms(&x, d, t).map_err(Fault::Core)?);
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
            sa(out, saturation::saturation_t(&f, t, l, v).map_err(Fault::Core)?);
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
            let f = if k == 16 { ancillary::surface_tension } else { ancillary::surface_tension_dt };
            one(out, f(&x, tc, t))?;
        }
        18 => anc!(rd, out, ancillary::ancillary_pressure_dt),
        19 => anc!(rd, out, ancillary::ancillary_liquid_density_dt),
        20 => anc!(rd, out, ancillary::ancillary_vapor_density_dt),
        21 => {
            let [tau] = rd.arr()?;
            let s = rd.counted(2, Rd::pe)?;
            let c = rd.rest(2, Rd::pe)?;
            dv(out, ideal::sinh_cosh_terms(&s, &c, tau).map_err(Fault::Core)?);
        }
        22 => {
            let [d, t] = rd.arr()?;
            let x = rd.rest(7, Rd::de)?;
            dv(out, residual::double_exp_terms(&x, d, t).map_err(Fault::Core)?);
        }
        23 => {
            fs!(rd, o, f, [t]);
            put(out, &density::spinodal_densities(&f, t).map_err(Fault::Core)?);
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
            sp(out, saturation_p::saturation_p_from_ancillary(&f, &a, &b, &c, tm, p).map_err(Fault::Core)?);
        }
        26 => {
            fs!(rd, o, f, [t, r]);
            let d = state::state_derived(&f, t, r).map_err(Fault::Core)?;
            put(out, &[d.kappa_t, d.alpha_p, d.mu_jt, d.kappa_s, d.gamma, d.kappa_isentropic]);
        }
        27 => {
            fs!(rd, o, f, [t, l, v]);
            vp(out, saturation::vaporization(&f, t, l, v).map_err(Fault::Core)?);
        }
        28 => {
            fs!(rd, o, f, [t, l, v]);
            let s: SaturationSlopes<T> = saturation::saturation_slopes(&f, t, l, v).map_err(Fault::Core)?;
            vp(out, s.vap);
            put(out, &[s.drho_l_dt, s.drho_v_dt, s.dh_l_dt, s.dh_v_dt, s.c_sat_l, s.c_sat_v]);
        }
        29 | 30 => {
            fs!(rd, o, f, [p, x, lo, hi]);
            let g = if k == 29 { flash::flash_ph } else { flash::flash_ps };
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
fn g4<T: Float>(k: u32, rd: &mut Rd<'_, T>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match k {
        32 => {
            fs!(rd, o, f, [p, q, t0, l, v]);
            qf(out, flash::flash_pq(&f, p, q, t0, l, v).map_err(Fault::Core)?);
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
            one(out, virial::joule_thomson_inversion_zero_density(&f, lo, hi))?;
        }
        _ => return Err(BAD_CALL),
    }
    Ok(())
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
    let mut rd = Rd::<T> { a: args, p: PhantomData };
    let r = match function {
        0..=7 => g0(function, &mut rd, out),
        8..=15 => g1(function, &mut rd, out),
        16..=23 => g2(function, &mut rd, out),
        24..=31 => g3(function, &mut rd, out),
        _ => g4(function, &mut rd, out),
    }
    .and_then(|()| rd.end());
    if r.is_err() {
        out.clear();
    }
    r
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
    SLOT.with(|s| {
        let Ok(mut g) = s.try_borrow_mut() else { return RM_HELMHOLTZ_WASM_BAD_CALL };
        let Slot { args, out, detail } = &mut *g;
        match call::<T>(function, args, out) {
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
        let Ok(mut g) = s.try_borrow_mut() else { return 0 };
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
/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_result_ptr() -> u32 {
    SLOT.with(|s| s.try_borrow().map_or(0, |g| addr(g.out.as_ptr())))
}
/// Number of `f64` values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_result_len() -> u32 {
    SLOT.with(|s| s.try_borrow().map_or(0, |g| u32::try_from(g.out.len()).unwrap_or(0)))
}
/// Address of the C error detail record of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_error_ptr() -> u32 {
    SLOT.with(|s| s.try_borrow().map_or(0, |g| addr(core::ptr::from_ref(&g.detail))))
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of function `function`; 0 if unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_helmholtz_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function).ok().and_then(|k| FUNCTION_NAMES.get(k)).map_or(0, |c| addr(c.as_ptr()))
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
