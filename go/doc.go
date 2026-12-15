// Package helmholtz calculates multiparameter Helmholtz equations of state for
// pure fluids. It ports this repository's Rust crate with the standard library
// only. Callers supply fluid coefficients. No real-fluid data are included.
// It calculates Helmholtz derivatives, state and response properties, density,
// saturation, vaporization, flash states, ancillary curves, and virial properties.
// Units are molar SI.
//
// # Types and errors
//
// The [Float] type set is ~float32 | ~float64, including named types.
// Supply coefficients through [Fluid], [Ideal], and [Residual].
// Fallible functions return a value and an error. Check errors before use.
// Use errors.Is with [ErrInvalidInput], [ErrNoValue], or [ErrNoConvergence].
// Use errors.As with [InvalidInputError], [NoValueError], or [NoConvergenceError].
//
// # Examples
//
// See the examples for [AncillaryPressure], [Alpha0], [DensityPt], and
// [NewStateDerived]. The README has complete programs and a function reference.
package helmholtz
