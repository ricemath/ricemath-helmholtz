# ricemath-helmholtz

A generic multiparameter Helmholtz equation-of-state engine for pure fluids in Rust, for `f32` and `f64`. A
fluid is caller data: the reducing values and the coefficients of the ideal-gas part (logarithm, power and
Planck-Einstein terms) and of the residual part (polynomial, exponential, Gaussian bell-shaped and non-analytic
terms) of the reduced Helmholtz energy `a / (R T) = alpha0(delta, tau) + alphar(delta, tau)`. The engine gives
the derivatives of both parts, the state from `(T, rho)` (pressure, energies, entropy, heat capacities, speed of
sound, fugacity coefficient), the density from `(p, T)`, the saturation state at a given temperature or pressure,
ancillary equations, virial coefficients and the `(p, T)` flash. `no_std`, no allocation (borrowed coefficient
slices), no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

The crate ships no fluid coefficients: no water, CO2 or refrigerant data. Fluid files come later, each after its
source and licence are read and recorded in `PROVENANCE.md`.

Units: molar SI. `T` in K, `rho` in mol/m^3, `p` in Pa, energies in J/mol, entropy and heat capacities in
J/(mol K), the speed of sound in m/s.

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the fluid data types, the ideal and residual parts
with their derivatives, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other modules row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`. The `(p, h)`
and `(p, s)` flashes are not in release 0.1.

Every function is checked against an mpmath oracle at 60 digits (an independent `mpmath.diff` computation at 110
digits must agree), against numpy and scipy textbook forms in float64, and by properties (limits, differences,
monotonic runs).

```rust
use ricemath_helmholtz::{PowerTerm, Residual, residual::alphar};

// a made-up residual part (no real fluid)
let power = [
    PowerTerm { n: -1.0_f64, d: 1, t: 1.5, l: 0, gamma: 0.0 },
    PowerTerm { n: 0.2, d: 3, t: 0.0, l: 1, gamma: 1.0 },
];
let res = Residual { power: &power, gauss: &[], nonanalytic: &[] };
let r = alphar(&res, 0.5, 1.2).unwrap();
let z = 1.0 + 0.5 * r.a_d; // the compressibility factor
assert!(z > 0.0 && z < 1.0);
```

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
