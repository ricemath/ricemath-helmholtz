// Package helmholtz provides a generic multiparameter Helmholtz equation-of-state
// engine for pure fluids. It ports the Rust crate ricemath-helmholtz in this
// repository. Fluid coefficients are caller data.
//
// Units are molar SI: temperature in K, density in mol/m^3, pressure in Pa,
// energies in J/mol, entropy and heat capacities in J/(mol K), speed of sound
// in m/s, and molar mass in kg/mol.
package helmholtz

// Version is the library version shared with the Rust crate.
const Version = "0.1.0"

// Float accepts both floating-point precisions and their named types.
type Float interface{ ~float32 | ~float64 }
