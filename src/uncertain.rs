//! Numbers with an uncertainty: the types of the `_u` and `_propagate` forms.
//!
//! A caller who wants no uncertainty never meets this module. A measured input is one
//! [`Measured`] number (value, standard deviation) in the place of one plain number. The
//! result is an [`Uncertain`] number: the value has the bits of the plain result, and the
//! standard deviation follows from the full gradient (see [`propagate`]).

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A number with its standard deviation. The standard deviation has the unit of the value.
///
/// # Example
///
/// ```
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(300.0_f64, 0.5).unwrap();
/// assert_eq!(t.value(), 300.0);
/// assert!(Measured::new(300.0_f64, -1.0).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Gives a measured number. The value is not checked here: the function that receives it
    /// checks the range, as the plain call does. Use it for each real input of a `_u` call.
    ///
    /// # Errors
    ///
    /// `BadStdDev` when `std_dev` is negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Use it for each measured input of a `_u` call.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] makes an input with no uncertainty.
    ///
    /// # How it fits
    ///
    /// Pass the result to a `_u` call, or read it back with [`Measured::value`]. Background
    /// reading: [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev >= T::ZERO && std_dev <= T::MAX {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Gives an exact measured number with standard deviation 0. Use it for an input that has
    /// no uncertainty.
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::uncertain::Measured;
    /// let t = Measured::exact(300.0_f64);
    /// assert_eq!(t.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] makes an input with a standard deviation.
    ///
    /// # How it fits
    ///
    /// It is [`Measured::new`] with a spread of zero. Background reading: [standard
    /// deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// Gives the value of a measured number, the same bits that went in. Use it to read the
    /// value back.
    ///
    /// # Usage
    ///
    /// Use it to read the value back.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the standard deviation.
    ///
    /// # How it fits
    ///
    /// Pair it with [`Measured::std_dev`]. Background reading: [expected
    /// value](https://en.wikipedia.org/wiki/Expected_value).
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// Gives the standard deviation of a measured number, in the unit of its value. Use it to
    /// read the spread back.
    ///
    /// # Usage
    ///
    /// Use it to read the standard deviation back.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.1).unwrap().std_dev(), 0.1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`] reads the value.
    ///
    /// # How it fits
    ///
    /// Pair it with [`Measured::value`]. Background reading: [standard
    /// deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The value plus or minus 2 standard deviations leaves the range of an input, or is
    /// near a corner of the formula.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value: the bits of the plain result.
    pub value: T,
    /// The standard deviation, with the unit of the value.
    pub std_dev: T,
    /// A warning, when the result is near a limit or a corner.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that is not available, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input } => {
                if input.is_empty() {
                    write!(f, "std_dev is negative, infinite or NaN")
                } else {
                    write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
                }
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the result and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The result.
    pub output: Uncertain<T>,
    /// The partial derivative with respect to each input, an exact input too.
    pub gradient: [T; N],
}

/// Checks a correlation matrix: symmetric, diagonal 1, positive semidefinite. Use it to test a
/// table before a `_propagate` call.
///
/// # Errors
///
/// `BadCorrelation` with the reason.
///
/// # Usage
///
/// Use it before you pass a correlation table to a `_propagate` form.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::uncertain::check_correlation;
/// assert!(check_correlation(&[[1.0, 0.5], [0.5, 1.0]]).is_ok());
/// assert!(check_correlation(&[[1.0, 2.0], [2.0, 1.0]]).is_err());
/// ```
///
/// # See also
///
/// [`propagate`] uses the table.
///
/// # How it fits
///
/// [`propagate`] runs this check on any table it gets. Background reading: [correlation
/// matrix](https://en.wikipedia.org/wiki/Correlation#Correlation_matrices).
pub fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        let d = at(r, i, i);
        if d.is_nan() || (d - 1.0).abs() > 0.0 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            let (a, b) = (at(r, i, j), at(r, j, i));
            if a.is_nan() || (a - b).abs() > 0.0 || a.abs() > 1.0 {
                return bad("is not symmetric or has an entry outside -1 to 1");
            }
        }
    }
    // Cholesky with a small tolerance: a pivot below -1e-12 means not semidefinite.
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            let pivot = at(&l, j, j);
            let cell = if i == j {
                if s < -1e-12 {
                    return bad("is not positive semidefinite");
                }
                // No NaN can reach `max`: every entry was checked above and is within -1 to 1.
                libm::sqrt(s.max(0.0))
            } else if pivot > 1e-9 {
                s / pivot
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            } else {
                0.0
            };
            if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *c = cell;
            }
        }
    }
    Ok(())
}

/// Entry `(i, j)` of a square table, 0 when outside.
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

/// The output standard deviation: the square root of the sum over i and j of
/// `g[i] g[j] u[i] u[j] r[i][j]`. `corr` is the identity when `None`. Use it to combine a
/// gradient with standard deviations.
///
/// # Errors
///
/// `BadStdDev` for a standard deviation that is negative, infinite or NaN; `BadCorrelation`
/// for an invalid matrix.
///
/// # Usage
///
/// Use it to combine a gradient and standard deviations into one result.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::uncertain::propagate;
/// let s = propagate(&[3.0, 4.0], &[1.0, 1.0], None).unwrap();
/// assert!((s - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`check_correlation`] checks the table alone.
///
/// # How it fits
///
/// It calls [`check_correlation`] before it sums. Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn propagate<const N: usize>(
    gradient: &[f64; N],
    std_dev: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<f64, UncertainError> {
    for u in std_dev {
        if !(*u >= 0.0 && *u <= f64::MAX) {
            return Err(UncertainError::BadStdDev { input: "" });
        }
    }
    if let Some(r) = corr {
        check_correlation(r)?;
    }
    let mut var = 0.0_f64;
    for (i, (gi, ui)) in gradient.iter().zip(std_dev.iter()).enumerate() {
        for (j, (gj, uj)) in gradient.iter().zip(std_dev.iter()).enumerate() {
            let rij = pair_correlation(corr, i, j);
            if *ui == 0.0 || rij == 0.0 {
                continue;
            }
            var += gi * ui * gj * uj * rij;
        }
    }
    if var.is_finite() {
        return Ok(libm::sqrt(var.max(0.0)));
    }
    scaled_variance_sqrt(gradient, std_dev, corr)
}

/// The correlation of inputs `i` and `j`: the table entry, or the identity when `None`.
fn pair_correlation<const N: usize>(corr: Option<&[[f64; N]; N]>, i: usize, j: usize) -> f64 {
    match corr {
        Some(r) => at(r, i, j),
        None if i == j => 1.0,
        None => 0.0,
    }
}

/// The square root of the sum when the plain sum overflows. With `m` the largest
/// `|gradient * std_dev|`, the result is `m * sqrt(sum of (g_i s_i / m)(g_j s_j / m) r_ij)`.
/// A NaN or an infinite value in that path is an error, never a zero.
fn scaled_variance_sqrt<const N: usize>(
    gradient: &[f64; N],
    std_dev: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<f64, UncertainError> {
    let unavailable = || {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "the combined standard deviation overflows",
        }))
    };
    let mut m = 0.0_f64;
    for (gi, ui) in gradient.iter().zip(std_dev.iter()) {
        if *ui == 0.0 {
            continue;
        }
        let a = (gi * ui).abs();
        if !a.is_finite() {
            return unavailable();
        }
        if a > m {
            m = a;
        }
    }
    let mut scaled = 0.0_f64;
    for (i, (gi, ui)) in gradient.iter().zip(std_dev.iter()).enumerate() {
        for (j, (gj, uj)) in gradient.iter().zip(std_dev.iter()).enumerate() {
            let rij = pair_correlation(corr, i, j);
            if *ui == 0.0 || rij == 0.0 {
                continue;
            }
            scaled += (gi * ui / m) * (gj * uj / m) * rij;
        }
    }
    if m.is_finite() && scaled.is_finite() {
        Ok(m * libm::sqrt(scaled.max(0.0)))
    } else {
        unavailable()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_checks_std_dev() {
        assert!(Measured::new(1.0_f64, 0.0).is_ok());
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                Measured::new(1.0_f64, bad),
                Err(UncertainError::BadStdDev { input: "" })
            );
        }
        assert_eq!(Measured::exact(2.0_f32).std_dev(), 0.0);
    }

    #[test]
    fn propagate_identity_and_linked() {
        let s = propagate(&[1.0, 1.0], &[1.0, 1.0], None).unwrap();
        assert!((s - core::f64::consts::SQRT_2).abs() < 1e-12);
        let r = [[1.0, 1.0], [1.0, 1.0]];
        let s = propagate(&[1.0, 1.0], &[1.0, 1.0], Some(&r)).unwrap();
        assert!((s - 2.0).abs() < 1e-12);
        let s = propagate(&[1.0, 1.0], &[0.0, 0.0], None).unwrap();
        assert_eq!(s, 0.0);
    }

    #[test]
    fn correlation_refused() {
        let g = [1.0, 1.0];
        let u = [1.0, 1.0];
        let asym = [[1.0, 0.5], [0.4, 1.0]];
        let diag = [[2.0, 0.0], [0.0, 1.0]];
        let indef = [[1.0, 2.0], [2.0, 1.0]];
        for m in [asym, diag, indef] {
            assert!(matches!(
                propagate(&g, &u, Some(&m)),
                Err(UncertainError::BadCorrelation { .. })
            ));
        }
        let three = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
        assert!(check_correlation(&three).is_err());
    }
}
