// Package helmholtzcgo calls the Rust Helmholtz engine through its optional C library.
// It requires cgo, a C compiler, and target/release/libricemath_helmholtz_capi.a,
// built with cargo build --release -p ricemath-helmholtz-capi from the checkout root.
// The pure Go package helmholtz is the default and needs no C toolchain.
// Wrappers share helmholtz coefficient, fluid, derivative, state, phase, saturation,
// and flash types. Unsuffixed functions use float64; F32 functions use float32.
// Each call owns its error detail. C arrays allow at most 64 terms per slice.
// With cgo disabled, only this documentation is built. The C ABI covers 16 numerical functions.
// Pure-Go-only functions: SinhCoshTerms, DoubleExpTerms, NewStateDerived, SpinodalDensities,
// NewVaporization, NewSaturationSlopes, AncillaryTemperature, SaturationPFromAncillary,
// AncillaryPressureDt, AncillaryLiquidDensityDt, AncillaryVaporDensityDt, SurfaceTension,
// SurfaceTensionDt, VirialBDt, JouleThomsonZeroDensity, JouleThomsonInversionZeroDensity,
// FlashPh, FlashPs, FlashTq, FlashPq, and FlashTrho.
package helmholtzcgo
