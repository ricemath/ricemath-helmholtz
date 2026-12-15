// Package helmholtz provides a generic multiparameter Helmholtz equation-of-state
// engine for pure fluids. It ports the Rust crate ricemath-helmholtz in this
// repository. Callers supply fluid coefficients; no real-fluid data are included.
// The package is pure Go and uses the standard library only. It needs no cgo.
//
// It calculates ideal and residual Helmholtz derivatives, state and response
// properties, density roots, saturation, vaporization, flash states, ancillary
// curves, and virial coefficients.
// Units are molar SI.
//
// # Types and errors
//
// The [Float] type set is ~float32 | ~float64. It accepts named types with those
// underlying types. Supply coefficients through [Fluid], [Ideal], and [Residual].
// Use one precision for coefficients and arguments. Keep shared slices unchanged.
//
// Fallible calculations return a value and an error. Check the error before
// using the value. Use errors.Is with [ErrInvalidInput], [ErrNoValue], or
// [ErrNoConvergence]. Use errors.As with [InvalidInputError], [NoValueError], or
// [NoConvergenceError].
//
// # Examples
//
// See the package examples for [AncillaryPressure], [Alpha0], [DensityPt], and
// [NewStateDerived]. The README has complete programs and a function reference.
// All examples use made-up coefficients and describe no real fluid.
package helmholtz
