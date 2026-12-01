//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, or outside the domain of the function.
    InvalidInput {
        /// The name of the argument, as in the signature (`"delta"`, `"tau"`, `"t"`, `"rho"`,
        /// `"p"`, ...), or the name of the field of a fluid or of a term (`"t_red"`, `"n"`,
        /// `"beta"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a finite value of the type, the state
    /// is mechanically unstable, or no root exists (the doc of each function says when).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration (a density solve, a saturation solve) did not meet its stop rule within
    /// its limit of steps, or it went to the trivial solution.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

/// Checks a rule of an input that is not a plain sign rule.
pub(crate) fn check_rule(name: &'static str, ok: bool, reason: &'static str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidInput { name, reason })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_non_negative, check_positive, check_rule};

    #[test]
    fn checks() {
        assert_eq!(check_positive("t", 2.5_f64), Ok(()));
        assert!(matches!(
            check_positive("t", 0.0_f64),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(check_positive("t", f32::NAN).is_err());
        assert!(check_positive("t", f64::INFINITY).is_err());
        assert_eq!(check_finite("v", -3.0_f64), Ok(()));
        assert!(check_finite("v", f64::NEG_INFINITY).is_err());
        assert_eq!(check_non_negative("delta", 0.0_f64), Ok(()));
        assert!(check_non_negative("delta", -1e-300_f64).is_err());
        assert!(check_non_negative("delta", f32::NAN).is_err());
        assert_eq!(check_rule("d", true, "r"), Ok(()));
        assert!(matches!(
            check_rule("d", false, "r"),
            Err(Error::InvalidInput { name: "d", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "t",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input t: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
