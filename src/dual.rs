//! Private value-with-gradient type and the shared finisher of the uncertain forms of the water
//! functions. The gradient is exact (chain rule); no comparison here drops a derivative: the
//! branch of each formula is chosen from the value, and the other side is built on request.

use crate::float::Float;
use crate::uncertain::{Unavailable, Uncertain, UncertainError, Warning, WarningKind, propagate};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value with its partial derivatives with respect to `N` inputs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dual<const N: usize> {
    pub v: f64,
    pub d: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn konst(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }

    pub(crate) fn var(i: usize, v: f64) -> Self {
        let mut d = [0.0; N];
        if let Some(slot) = d.get_mut(i) {
            *slot = 1.0;
        }
        Self { v, d }
    }

    fn chain(self, v: f64, slope: f64) -> Self {
        let mut d = self.d;
        for x in &mut d {
            *x *= slope;
        }
        Self { v, d }
    }

    pub(crate) fn exp(self) -> Self {
        let e = libm::exp(self.v);
        self.chain(e, e)
    }

    pub(crate) fn expm1(self) -> Self {
        self.chain(libm::expm1(self.v), libm::exp(self.v))
    }

    pub(crate) fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.chain(s, 0.5 / s)
    }

    pub(crate) fn atan(self) -> Self {
        self.chain(libm::atan(self.v), 1.0 / (1.0 + self.v * self.v))
    }

    pub(crate) fn log1p(self) -> Self {
        self.chain(libm::log1p(self.v), 1.0 / (1.0 + self.v))
    }

    pub(crate) fn powf(self, e: f64) -> Self {
        self.chain(libm::pow(self.v, e), e * libm::pow(self.v, e - 1.0))
    }

    pub(crate) fn powi(self, k: u32) -> Self {
        if k == 0 {
            return Self::konst(1.0);
        }
        let mut out = self;
        for _ in 1..k {
            out = out * self;
        }
        out
    }

    pub(crate) fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x += y;
        }
        Self { v: self.v + o.v, d }
    }
}

impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self + (-o)
    }
}

impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.chain(-self.v, -1.0)
    }
}

impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for ((x, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *x = a * o.v + self.v * b;
        }
        Self { v: self.v * o.v, d }
    }
}

impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut d = [0.0; N];
        for ((x, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *x = (a - q * b) / o.v;
        }
        Self { v: q, d }
    }
}

impl<const N: usize> Add<f64> for Dual<N> {
    type Output = Self;
    fn add(self, o: f64) -> Self {
        Self {
            v: self.v + o,
            d: self.d,
        }
    }
}

impl<const N: usize> Sub<f64> for Dual<N> {
    type Output = Self;
    fn sub(self, o: f64) -> Self {
        Self {
            v: self.v - o,
            d: self.d,
        }
    }
}

impl<const N: usize> Mul<f64> for Dual<N> {
    type Output = Self;
    fn mul(self, o: f64) -> Self {
        self.chain(self.v * o, o)
    }
}

impl<const N: usize> Div<f64> for Dual<N> {
    type Output = Self;
    fn div(self, o: f64) -> Self {
        self.chain(self.v / o, 1.0 / o)
    }
}

/// One measured input: its name, nominal value, standard deviation and range.
#[derive(Clone, Copy)]
pub(crate) struct Inp {
    pub name: &'static str,
    pub x: f64,
    pub u: f64,
    pub lo: f64,
    pub hi: f64,
    /// The lower limit itself is not allowed (`t > 0`).
    pub open_lo: bool,
}

/// The reason text that names an input.
fn infinite_slope(name: &str) -> &'static str {
    match name {
        "t" => "the slope with respect to t is infinite or has no single value",
        "rho" => "the slope with respect to rho is infinite or has no single value",
        "cp" => "the slope with respect to cp is infinite or has no single value",
        "cv" => "the slope with respect to cv is infinite or has no single value",
        "viscosity" => "the slope with respect to viscosity is infinite or has no single value",
        "drho_dp" => "the slope with respect to drho_dp is infinite or has no single value",
        "drho_dp_ref" => "the slope with respect to drho_dp_ref is infinite or has no single value",
        _ => "a slope is infinite or has no single value",
    }
}

/// The index of the largest `|g u|`, to name the input that drives a seam.
pub(crate) fn driver<const N: usize>(g: &[f64; N], u: &[f64; N]) -> usize {
    let mut best = 0;
    let mut size = -1.0;
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        let c = (gi * ui).abs();
        if c > size {
            size = c;
            best = i;
        }
    }
    best
}

/// The name of the input `i`.
pub(crate) fn name_of<const N: usize>(names: &[&'static str; N], i: usize) -> &'static str {
    names.get(i).copied().unwrap_or("")
}

/// The list of inputs, from names, nominal values and standard deviations. The input `t` and
/// the inputs named in `open` have an open lower limit 0.
pub(crate) fn inputs<T: Float, const N: usize>(
    names: [&'static str; N],
    x: [T; N],
    u: [T; N],
    open: &[&str],
) -> [Inp; N] {
    let mut out = [Inp {
        name: "",
        x: 0.0,
        u: 0.0,
        lo: 0.0,
        hi: f64::INFINITY,
        open_lo: false,
    }; N];
    for (slot, ((name, xv), uv)) in out.iter_mut().zip(names.iter().zip(x).zip(u)) {
        slot.name = name;
        slot.x = xv.to_f64();
        slot.u = uv.to_f64();
        slot.open_lo = open.contains(name);
    }
    out
}

/// The standard deviation of a quantity with gradient `g`, with the table of the output.
pub(crate) fn sd_of<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> f64 {
    let g2 = g.map(|x| if x.is_finite() { x } else { 0.0 });
    propagate(&g2, u, corr).unwrap_or(0.0)
}

/// Validates the standard deviations and the table before the plain call.
pub(crate) fn check_inputs<const N: usize>(
    inp: &[Inp; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<(), UncertainError> {
    for i in inp {
        if !(0.0..=f64::MAX).contains(&i.u) {
            return Err(UncertainError::BadStdDev { input: i.name });
        }
    }
    propagate(&[0.0; N], &inp.map(|i| i.u), corr)?;
    Ok(())
}

/// The other side of a seam: its full gradient and the step of the output value.
pub(crate) struct Alt<const N: usize> {
    pub gradient: [f64; N],
    pub step: f64,
    pub input: &'static str,
}

/// Builds the result from the value of the plain call and the exact gradient.
/// `strict` is the `_propagate` rule. `warn` names an input for a seam that is not a jump.
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    inp: &[Inp; N],
    corr: Option<&[[f64; N]; N]>,
    strict: bool,
    alt: Option<Alt<N>>,
    warn: Option<&'static str>,
) -> Result<(Uncertain<T>, [f64; N]), UncertainError> {
    let u = inp.map(|i| i.u);
    let mut grad = g;
    for ((gi, ui), input) in grad.iter_mut().zip(u).zip(inp) {
        if !gi.is_finite() {
            if strict || ui > 0.0 {
                return Err(UncertainError::Unavailable(Unavailable {
                    reason: infinite_slope(input.name),
                }));
            }
            *gi = 0.0;
        }
    }
    let mut sd = sd_of(&grad, &u, corr);
    let mut warning = None;
    if let Some(a) = alt {
        let (g2, sd2, name) = merge_seam(&a, grad, sd, &u, corr)?;
        grad = g2;
        sd = sd2;
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: name,
        });
    }
    if warning.is_none() {
        if let Some(name) = warn {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    if warning.is_none() {
        for i in inp {
            if i.u > 0.0 {
                let low = i.x - 2.0 * i.u;
                let out_lo = if i.open_lo { low <= i.lo } else { low < i.lo };
                if out_lo || i.x + 2.0 * i.u > i.hi {
                    warning = Some(Warning {
                        kind: WarningKind::NearLimit,
                        input: i.name,
                    });
                    break;
                }
            }
        }
    }
    let sd_t = T::from_f64(sd);
    if !sd_t.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite in the type",
        }));
    }
    Ok((
        Uncertain {
            value,
            std_dev: sd_t,
            warning,
        },
        grad,
    ))
}

/// Joins the two sides of a seam: a corner gives the larger standard deviation plus the step,
/// with the gradient scaled to agree; a jump is unavailable.
fn merge_seam<const N: usize>(
    a: &Alt<N>,
    grad: [f64; N],
    sd: f64,
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<([f64; N], f64, &'static str), UncertainError> {
    if a.gradient.iter().any(|x| !x.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "a slope on the other side of a formula change is not finite",
        }));
    }
    let sd_alt = sd_of(&a.gradient, u, corr);
    let (big, mut gb) = if sd_alt > sd {
        (sd_alt, a.gradient)
    } else {
        (sd, grad)
    };
    if a.step > 0.01 * big {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the output jumps at a formula change within 2 standard deviations",
        }));
    }
    let total = big + a.step;
    if big > 0.0 {
        for x in &mut gb {
            *x *= total / big;
        }
    }
    Ok((gb, total, a.input))
}
