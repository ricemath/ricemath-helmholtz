//! The caller data of a fluid: the reducing values, the ideal-gas part, the residual terms,
//! and the shared result type [`Derivs`].
//!
//! Design points G2 and G4 (`PLAN.md`). The crate ships no fluid: every coefficient is a
//! caller input, borrowed as a slice (no allocation). The checks of this module run at the
//! start of every function that takes the data.
//!
//! The reduced Helmholtz energy is `a / (R T) = alpha0(delta, tau) + alphar(delta, tau)` with
//! `delta = rho / rho_red` and `tau = t_red / T`.

use crate::error::{Error, check_finite, check_non_negative, check_positive, check_rule};
use crate::float::Float;

/// The value and the first and second partial derivatives of a reduced Helmholtz function
/// `alpha(delta, tau)` (plain partial derivatives, not multiplied by `delta` or `tau`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Derivs<T> {
    /// `alpha`.
    pub a: T,
    /// `d alpha / d delta`.
    pub a_d: T,
    /// `d alpha / d tau`.
    pub a_t: T,
    /// `d2 alpha / d delta2`.
    pub a_dd: T,
    /// `d2 alpha / d delta d tau`.
    pub a_dt: T,
    /// `d2 alpha / d tau2`.
    pub a_tt: T,
}

impl<T: Float> Derivs<T> {
    /// Makes an empty set of energy contributions. Use it as a starting point when you add model
    /// terms.
    ///
    /// All six values 0.
    ///
    /// # How it fits
    ///
    /// Start a sum here and add contributions with [`crate::fluid::Derivs::plus`], then use
    /// [`crate::fluid::Derivs::to_array`] if an ordered output is needed. Background reading:
    /// [additive identity](https://en.wikipedia.org/wiki/Additive_identity).
    ///
    /// # Usage
    ///
    /// Use as a dimensionless derivative accumulator before adding contributions.
    /// No inputs or validation; use [`crate::alpha0`] or [`crate::alphar`] to evaluate a model.
    /// Zero derivatives alone do not describe a complete thermodynamic state.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::Derivs;
    /// let d = Derivs::<f64>::zero();
    /// assert_eq!(d.to_array(), [0.0; 6]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::plus`] adds contributions; [`Self::to_array`] exposes the six fields.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#derivs-accessors`.
    /// - Status: complete (definition).
    #[must_use]
    pub fn zero() -> Self {
        Self {
            a: T::ZERO,
            a_d: T::ZERO,
            a_t: T::ZERO,
            a_dd: T::ZERO,
            a_dt: T::ZERO,
            a_tt: T::ZERO,
        }
    }

    /// Combines two contributions to energy and its rates of change. Use it when both
    /// contributions describe the same conditions.
    ///
    /// The sum, field by field (`self + other`).
    ///
    /// # How it fits
    ///
    /// Combine [`crate::ideal::alpha0`] and [`crate::residual::alphar`], or add
    /// [`crate::ideal::sinh_cosh_terms`] to an ideal part, with this method. Background reading:
    /// [addition](https://en.wikipedia.org/wiki/Addition).
    ///
    /// # Usage
    ///
    /// Use to combine plain dimensionless partial derivatives at the same `(delta, tau)`.
    /// Use [`crate::alphar`] for its prescribed residual summation order.
    /// No finiteness checks: NaN and overflow propagate; do not mix scaled derivatives.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::{Derivs, Ideal, alpha0};
    /// let ideal = Ideal { a1: 0.0_f64, a2: 0.0, c: 2.5, power: &[], planck: &[] };
    /// let d = alpha0(&ideal, 1.0, 1.0).unwrap();
    /// assert_eq!(Derivs::zero().plus(d).to_array(), d.to_array());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::zero`] starts an accumulator; [`crate::alphar`] sums residual term kinds.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#derivs-accessors`.
    /// - Status: complete (definition).
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            a: self.a + other.a,
            a_d: self.a_d + other.a_d,
            a_t: self.a_t + other.a_t,
            a_dd: self.a_dd + other.a_dd,
            a_dt: self.a_dt + other.a_dt,
            a_tt: self.a_tt + other.a_tt,
        }
    }

    /// Puts the six energy values into a fixed list. Use it to pass them to code that reads
    /// values in order.
    ///
    /// The fields in the order of the fixture output codes: 0 `a`, 1 `a_d`, 2 `a_t`, 3 `a_dd`,
    /// 4 `a_dt`, 5 `a_tt`.
    ///
    /// # How it fits
    ///
    /// Use this after [`crate::ideal::alpha0`], [`crate::residual::alphar`] or
    /// [`crate::fluid::Derivs::plus`] when an output routine expects an ordered list. Background
    /// reading: [array](https://en.wikipedia.org/wiki/Array_(data_structure)).
    ///
    /// # Usage
    ///
    /// Use for a fixed array of dimensionless values in documented field order.
    /// Use named fields for individual derivatives to avoid confusing `a_dt` with `a_tt`.
    /// No scaling or finiteness validation is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::{Derivs, Ideal, alpha0};
    /// let ideal = Ideal { a1: 0.0_f64, a2: 0.0, c: 2.5, power: &[], planck: &[] };
    /// let d: Derivs<f64> = alpha0(&ideal, 1.0, 1.0).unwrap();
    /// assert_eq!(d.to_array(), [0.0, 1.0, 2.5, -1.0, 0.0, -2.5]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::plus`] combines derivative sets; [`crate::alpha0`] evaluates ideal derivatives.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#derivs-accessors`.
    /// - Status: complete (definition).
    #[must_use]
    pub fn to_array(self) -> [T; 6] {
        [self.a, self.a_d, self.a_t, self.a_dd, self.a_dt, self.a_tt]
    }

    /// `Ok(self)` when all six values are finite, else [`Error::NoValue`].
    pub(crate) fn finite(self) -> Result<Self, Error> {
        if self.to_array().iter().all(|v| v.is_finite()) {
            Ok(self)
        } else {
            Err(Error::NoValue {
                reason: "a derivative is not a finite value of the type",
            })
        }
    }
}

/// A power term of the ideal part: `n tau^t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdealPower<T> {
    /// The coefficient `n` (finite).
    pub n: T,
    /// The exponent `t` (finite, any sign).
    pub t: T,
}

/// A Planck-Einstein term of the ideal part: `v ln(1 - exp(-theta tau))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanckEinstein<T> {
    /// The coefficient `v` (finite).
    pub v: T,
    /// The reduced characteristic temperature `theta` (finite, greater than 0).
    pub theta: T,
}

/// The ideal-gas part: `alpha0 = ln(delta) + a1 + a2 tau + c ln(tau)` plus the power terms
/// `n tau^t` plus the Planck-Einstein terms `v ln(1 - exp(-theta tau))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ideal<'a, T> {
    /// The constant `a1` (it sets the reference of the entropy).
    pub a1: T,
    /// The coefficient `a2` of `tau` (it sets the reference of the energy).
    pub a2: T,
    /// The coefficient `c` of `ln(tau)` (`c + 1` is `cp0 / R` without the other terms).
    pub c: T,
    /// The power terms.
    pub power: &'a [IdealPower<T>],
    /// The Planck-Einstein terms.
    pub planck: &'a [PlanckEinstein<T>],
}

impl<T: Float> Ideal<'_, T> {
    /// Checks whether your ideal-gas model has valid numbers. Use this before you use a new set
    /// of coefficients.
    ///
    /// Checks the input rules: every value finite, every `theta > 0`.
    ///
    /// # How it fits
    ///
    /// Use this for an isolated ideal part before [`crate::ideal::alpha0`], or use
    /// [`crate::fluid::Fluid::check`] to check the complete model. Background reading: [data
    /// validation](https://en.wikipedia.org/wiki/Data_validation).
    ///
    /// # Usage
    ///
    /// Use to validate caller-supplied dimensionless ideal coefficients before evaluation.
    /// Every field must be finite; Planck-Einstein `theta > 0`; other exponents may be negative.
    /// Use [`Fluid::check`] for a whole fluid; [`crate::alpha0`] also checks `delta, tau`.
    /// Passing this check does not guarantee finite derivatives at every evaluation point.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the first bad field (`a1`, `a2`, `c`, `n`,
    /// `t`, `v`, `theta`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::Ideal;
    /// let ideal = Ideal { a1: 0.0_f64, a2: 0.0, c: 2.5, power: &[], planck: &[] };
    /// assert!(ideal.check().is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fluid::check`] validates all fluid data; [`crate::alpha0`] evaluates the ideal part.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#idealcheck`.
    /// - Status: complete (definition).
    pub fn check(&self) -> Result<(), Error> {
        check_finite("a1", self.a1)?;
        check_finite("a2", self.a2)?;
        check_finite("c", self.c)?;
        for term in self.power {
            check_finite("n", term.n)?;
            check_finite("t", term.t)?;
        }
        for term in self.planck {
            check_finite("v", term.v)?;
            check_positive("theta", term.theta)?;
        }
        Ok(())
    }
}

/// A power term of the residual part: `n delta^d tau^t` (`l = 0`, a polynomial term) or
/// `n delta^d tau^t exp(-gamma delta^l)` (`l >= 1`, an exponential term).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerTerm<T> {
    /// The coefficient `n` (finite).
    pub n: T,
    /// The density exponent `d` (at least 1, at most 64).
    pub d: u32,
    /// The temperature exponent `t` (finite).
    pub t: T,
    /// The exponent `l` of the exponential (0: no exponential; at most 64).
    pub l: u32,
    /// The factor `gamma` of the exponential (finite and greater than 0 when `l >= 1`; not
    /// used when `l = 0`).
    pub gamma: T,
}

/// A Gaussian bell-shaped term of the residual part:
/// `n delta^d tau^t exp(-eta (delta - epsilon)^2 - beta (tau - gamma)^2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussTerm<T> {
    /// The coefficient `n` (finite).
    pub n: T,
    /// The density exponent `d` (at least 1, at most 64).
    pub d: u32,
    /// The temperature exponent `t` (finite).
    pub t: T,
    /// `eta` (finite, at least 0).
    pub eta: T,
    /// `beta` (finite, at least 0).
    pub beta: T,
    /// `gamma` (finite).
    pub gamma: T,
    /// `epsilon` (finite).
    pub epsilon: T,
}

/// A non-analytic term of the residual part (the form for the critical region):
/// `n Delta^b delta psi` with `theta = (1 - tau) + A ((delta - 1)^2)^(1 / (2 beta))`,
/// `Delta = theta^2 + B ((delta - 1)^2)^a` and
/// `psi = exp(-C (delta - 1)^2 - D (tau - 1)^2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NonAnalyticTerm<T> {
    /// The coefficient `n` (finite).
    pub n: T,
    /// `a` (finite, at least 1).
    pub a: T,
    /// `b` (finite, greater than 0).
    pub b: T,
    /// `beta` (greater than 0, at most 1/2).
    pub beta: T,
    /// `A` (finite, greater than 0).
    pub big_a: T,
    /// `B` (finite, greater than 0).
    pub big_b: T,
    /// `C` (finite, greater than 0).
    pub big_c: T,
    /// `D` (finite, greater than 0).
    pub big_d: T,
}

/// The residual part: the sum of the power, Gaussian and non-analytic terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Residual<'a, T> {
    /// The polynomial and exponential terms.
    pub power: &'a [PowerTerm<T>],
    /// The Gaussian bell-shaped terms.
    pub gauss: &'a [GaussTerm<T>],
    /// The non-analytic terms.
    pub nonanalytic: &'a [NonAnalyticTerm<T>],
}

/// The largest density exponent and exponential exponent of a term.
pub(crate) const MAX_EXPONENT: u32 = 64;

pub(crate) fn check_power_terms<T: Float>(terms: &[PowerTerm<T>]) -> Result<(), Error> {
    for term in terms {
        check_finite("n", term.n)?;
        check_rule(
            "d",
            (1..=MAX_EXPONENT).contains(&term.d),
            "must be in 1..=64",
        )?;
        check_finite("t", term.t)?;
        check_rule("l", term.l <= MAX_EXPONENT, "must be at most 64")?;
        if term.l > 0 {
            check_positive("gamma", term.gamma)?;
        }
    }
    Ok(())
}

pub(crate) fn check_gauss_terms<T: Float>(terms: &[GaussTerm<T>]) -> Result<(), Error> {
    for term in terms {
        check_finite("n", term.n)?;
        check_rule(
            "d",
            (1..=MAX_EXPONENT).contains(&term.d),
            "must be in 1..=64",
        )?;
        check_finite("t", term.t)?;
        check_non_negative("eta", term.eta)?;
        check_non_negative("beta", term.beta)?;
        check_finite("gamma", term.gamma)?;
        check_finite("epsilon", term.epsilon)?;
    }
    Ok(())
}

pub(crate) fn check_nonanalytic_terms<T: Float>(terms: &[NonAnalyticTerm<T>]) -> Result<(), Error> {
    for term in terms {
        check_finite("n", term.n)?;
        check_rule(
            "a",
            term.a.is_finite() && term.a >= T::ONE,
            "must be finite and at least 1",
        )?;
        check_positive("b", term.b)?;
        check_rule(
            "beta",
            term.beta > T::ZERO && term.beta <= T::HALF,
            "must be greater than 0 and at most 1/2",
        )?;
        check_positive("big_a", term.big_a)?;
        check_positive("big_b", term.big_b)?;
        check_positive("big_c", term.big_c)?;
        check_positive("big_d", term.big_d)?;
    }
    Ok(())
}

impl<T: Float> Residual<'_, T> {
    /// Checks whether your model for molecular interactions has valid numbers. Use this to catch
    /// bad coefficients before a calculation.
    ///
    /// Checks the input rules of every term (the field docs of the term types).
    ///
    /// # How it fits
    ///
    /// Use this before [`crate::residual::alphar`] when working with residual terms alone;
    /// [`crate::fluid::Fluid::check`] also checks the ideal part and physical constants.
    /// Background reading: [data validation](https://en.wikipedia.org/wiki/Data_validation).
    ///
    /// # Usage
    ///
    /// Use to validate dimensionless residual coefficients without evaluating them.
    /// Power: finite `n,t`, `1 <= d <= 64`, `l <= 64`; finite `gamma > 0` if `l > 0`.
    /// Gaussian: finite fields, `1 <= d <= 64`, `eta,beta >= 0`.
    /// Non-analytic: finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, `A,B,C,D > 0`.
    /// Use [`Fluid::check`] for a whole fluid; [`crate::alphar`] also checks `delta, tau`.
    /// Valid coefficients can still give undefined derivatives at `delta = tau = 1`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the first bad field, in the order power,
    /// Gaussian, non-analytic terms.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::{PowerTerm, Residual};
    /// let power = [PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
    /// let residual = Residual { power: &power, gauss: &[], nonanalytic: &[] };
    /// assert!(residual.check().is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fluid::check`] validates the full fluid; [`crate::alphar`] evaluates all residual terms.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#residualcheck`.
    /// - Status: complete (definition).
    pub fn check(&self) -> Result<(), Error> {
        check_power_terms(self.power)?;
        check_gauss_terms(self.gauss)?;
        check_nonanalytic_terms(self.nonanalytic)
    }
}

/// A pure fluid: the reducing values, the constants and the two parts of the Helmholtz
/// energy. Units: K, mol/m^3, J/(mol K), kg/mol, Pa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fluid<'a, T> {
    /// The reducing temperature (`tau = t_red / T`).
    pub t_red: T,
    /// The reducing density (`delta = rho / rho_red`).
    pub rho_red: T,
    /// The molar gas constant of the equation of state, J/(mol K).
    pub r: T,
    /// The molar mass, kg/mol (only the speed of sound needs it).
    pub molar_mass: T,
    /// The critical temperature of the equation of state.
    pub t_crit: T,
    /// The critical pressure of the equation of state.
    pub p_crit: T,
    /// The critical density of the equation of state.
    pub rho_crit: T,
    /// The largest density that a solver searches (greater than `rho_crit`).
    pub rho_max: T,
    /// The ideal-gas part.
    pub ideal: Ideal<'a, T>,
    /// The residual part.
    pub residual: Residual<'a, T>,
}

impl<T: Float> Fluid<'_, T> {
    /// Checks all of the data that you supply for a substance. Use this when you load a new
    /// model.
    ///
    /// Checks the input rules: the eight values finite and greater than 0, `rho_max >
    /// rho_crit`, then [`Ideal::check`] and [`Residual::check`].
    ///
    /// # How it fits
    ///
    /// Call this when loading caller data, then use [`crate::state::state`] or a solver such as
    /// [`crate::density::density_pt`]. The separate [`crate::fluid::Ideal::check`] and
    /// [`crate::fluid::Residual::check`] methods check smaller pieces. Background reading: [data
    /// validation](https://en.wikipedia.org/wiki/Data_validation).
    ///
    /// # Usage
    ///
    /// Use to validate complete caller data before evaluating states or solving roots.
    /// All eight constants must be finite and positive, with `rho_max > rho_crit`.
    /// Temperatures are K, densities mol/m^3, pressure Pa, `r` J/(mol K), mass kg/mol.
    /// [`Ideal::check`] and [`Residual::check`] define dimensionless coefficient ranges.
    /// Use those checks for isolated coefficient sets. Do not supply mass density or g/mol.
    /// This checks the mathematical domain, not physical accuracy or EOS validity ranges.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first non-finite or non-positive constant,
    /// `rho_max` when it is not above `rho_crit`, or an invalid ideal/residual field.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::{Fluid, Ideal, Residual};
    /// // Synthetic ideal-gas model; constants are illustrative caller data.
    /// let fluid = Fluid {
    ///     t_red: 1.0_f64, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
    ///     t_crit: 1.0, p_crit: 1.0, rho_crit: 1.0, rho_max: 10.0,
    ///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
    ///     residual: Residual { power: &[], gauss: &[], nonanalytic: &[] },
    /// };
    /// assert!(fluid.check().is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`Ideal::check`] and [`Residual::check`] validate the two coefficient sets separately.
    /// # References
    ///
    /// - Method: `docs/methods/fluid.md#fluidcheck`.
    /// - Status: complete (definition).
    pub fn check(&self) -> Result<(), Error> {
        check_positive("t_red", self.t_red)?;
        check_positive("rho_red", self.rho_red)?;
        check_positive("r", self.r)?;
        check_positive("molar_mass", self.molar_mass)?;
        check_positive("t_crit", self.t_crit)?;
        check_positive("p_crit", self.p_crit)?;
        check_positive("rho_crit", self.rho_crit)?;
        check_positive("rho_max", self.rho_max)?;
        check_rule(
            "rho_max",
            self.rho_max > self.rho_crit,
            "must be greater than rho_crit",
        )?;
        self.ideal.check()?;
        self.residual.check()
    }
}

/// The phase that a density solve looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Phase {
    /// The mechanically stable root of largest density.
    Liquid,
    /// The mechanically stable root of smallest density.
    Vapor,
    /// The mechanically stable root of least Gibbs energy (the vapor root on a tie).
    Stable,
}

/// A term of an ancillary equation: `n theta^t` with `theta = 1 - T / t_crit`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AncillaryTerm<T> {
    /// The coefficient `n` (finite).
    pub n: T,
    /// The exponent `t` (finite, greater than 0).
    pub t: T,
}

#[cfg(test)]
mod tests {
    use super::{
        Derivs, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, PlanckEinstein, PowerTerm,
        Residual,
    };
    use crate::error::Error;

    const P: [PowerTerm<f64>; 1] = [PowerTerm {
        n: 0.5,
        d: 1,
        t: 1.0,
        l: 0,
        gamma: 0.0,
    }];
    const G: [GaussTerm<f64>; 1] = [GaussTerm {
        n: 0.1,
        d: 2,
        t: 1.0,
        eta: 1.0,
        beta: 1.0,
        gamma: 1.0,
        epsilon: 1.0,
    }];
    const N: [NonAnalyticTerm<f64>; 1] = [NonAnalyticTerm {
        n: -0.01,
        a: 3.5,
        b: 0.9,
        beta: 0.3,
        big_a: 0.3,
        big_b: 0.2,
        big_c: 30.0,
        big_d: 600.0,
    }];
    const IP: [IdealPower<f64>; 1] = [IdealPower { n: 1.0, t: -1.0 }];
    const PE: [PlanckEinstein<f64>; 1] = [PlanckEinstein { v: 1.0, theta: 2.0 }];

    fn fluid() -> Fluid<'static, f64> {
        Fluid {
            t_red: 400.0,
            rho_red: 5000.0,
            r: 8.314,
            molar_mass: 0.05,
            t_crit: 400.0,
            p_crit: 4e6,
            rho_crit: 5000.0,
            rho_max: 30000.0,
            ideal: Ideal {
                a1: 0.0,
                a2: 0.0,
                c: 2.5,
                power: &IP,
                planck: &PE,
            },
            residual: Residual {
                power: &P,
                gauss: &G,
                nonanalytic: &N,
            },
        }
    }

    fn name(r: Result<(), Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        }
    }

    #[test]
    fn a_valid_fluid_passes() {
        assert_eq!(fluid().check(), Ok(()));
    }

    #[test]
    fn checks_name_the_field() {
        let mut f = fluid();
        f.rho_max = 4000.0;
        assert_eq!(name(f.check()), "rho_max");
        let f = Fluid {
            r: f64::NAN,
            ..fluid()
        };
        assert_eq!(name(f.check()), "r");
        let pe = [PlanckEinstein { v: 1.0, theta: 0.0 }];
        let mut f = fluid();
        f.ideal.planck = &pe;
        assert_eq!(name(f.check()), "theta");
        let p = [PowerTerm { d: 0, ..P[0] }];
        let mut f = fluid();
        f.residual.power = &p;
        assert_eq!(name(f.check()), "d");
        let p = [PowerTerm {
            l: 2,
            gamma: 0.0,
            ..P[0]
        }];
        f.residual.power = &p;
        assert_eq!(name(f.check()), "gamma");
        let g = [GaussTerm { eta: -1.0, ..G[0] }];
        let mut f = fluid();
        f.residual.gauss = &g;
        assert_eq!(name(f.check()), "eta");
        let n = [NonAnalyticTerm { beta: 0.6, ..N[0] }];
        let mut f = fluid();
        f.residual.nonanalytic = &n;
        assert_eq!(name(f.check()), "beta");
        let n = [NonAnalyticTerm { a: 0.5, ..N[0] }];
        f.residual.nonanalytic = &n;
        assert_eq!(name(f.check()), "a");
    }

    #[test]
    fn derivs_plus_and_array() {
        let one = Derivs {
            a: 1.0_f64,
            a_d: 2.0,
            a_t: 3.0,
            a_dd: 4.0,
            a_dt: 5.0,
            a_tt: 6.0,
        };
        let s = one.plus(Derivs::zero()).plus(one);
        assert_eq!(
            s.to_array().map(f64::to_bits),
            [2.0, 4.0, 6.0, 8.0, 10.0, 12.0].map(f64::to_bits)
        );
        assert!(one.finite().is_ok());
        let bad = Derivs {
            a_tt: f64::NAN,
            ..one
        };
        assert!(matches!(bad.finite(), Err(Error::NoValue { .. })));
    }

    /// Given equal maximum and critical densities, when checked, then `rho_max` is invalid.
    #[test]
    fn maximum_density_must_strictly_exceed_critical() {
        let mut f = fluid();
        f.rho_max = f.rho_crit;
        assert_eq!(name(f.check()), "rho_max");
    }

    /// Given either signed zero beta, when checked, then the nonanalytic term is invalid.
    #[test]
    fn nonanalytic_beta_excludes_zero() {
        for beta in [0.0, -0.0] {
            let n = [NonAnalyticTerm { beta, ..N[0] }];
            let mut f = fluid();
            f.residual.nonanalytic = &n;
            assert_eq!(name(f.check()), "beta");
        }
    }
}
