# ricemath-helmholtz

This Rust crate calculates the thermodynamic properties of a pure fluid.
It uses a multiparameter Helmholtz equation of state, with Planck-Einstein terms and the Akasaka saturation iteration.
It is for engineers and scientists. All values are in molar SI units.
You supply the fluid coefficients. The crate contains no data for water, CO2, refrigerants or other real fluids.

- `no_std`: the `std` feature is optional.
- No allocation: the crate borrows the coefficient slices.
- No unsafe code: the crate uses `#![forbid(unsafe_code)]`.
- `f32` and `f64` through the sealed `Float` trait.
- The same bits on every platform: transcendental operations use `libm`.

## Install

```sh
cargo add ricemath-helmholtz
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-helmholtz = "0.1"
```

For `no_std`, add `default-features = false` to the dependency.

For JavaScript, run `npm install @ricemath/helmholtz`. See [docs/wasm.md](docs/wasm.md).

## Example

This example calculates a state from temperature (K) and molar density (mol/m³).
It uses a synthetic ideal gas with empty residual terms. It is not a real-fluid model.
Replace the constants and the coefficient slices with your own consistent fluid data.
The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs this code.

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};
let ideal = Ideal { a1: 0.0_f64, a2: 0.0, c: 2.5, power: &[], planck: &[], };
let residual = Residual { power: &[], gauss: &[], nonanalytic: &[], };
let fluid = Fluid { t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.028,
    t_crit: 300.0, p_crit: 1e6, rho_crit: 1000.0, rho_max: 5000.0, ideal, residual, };
let point = state(&fluid, 300.0, 1.0)?;
assert!((point.p - 1.0 * fluid.r * 300.0).abs() < 1e-10); // Pa
assert!(point.cp > point.cv); // J/(mol K)
assert!(point.w > 0.0); // m/s
Ok::<(), Error>(())
```

## What you can calculate

The [how-to guide index](docs/guide/index.md) has the section “Which function do I need?”. Or select a task:

- [Calculate pressure, energy and heat capacities from temperature and density](docs/guide/state-from-temperature-and-density.md).
- [Calculate density and flash from pressure and temperature](docs/guide/density-and-flash-from-pressure-and-temperature.md).
- [Calculate vapor-liquid saturation at temperature or pressure](docs/guide/saturation-from-temperature-or-pressure.md).
- [Estimate vapor pressure and saturated densities with ancillary equations](docs/guide/vapor-pressure-and-saturated-densities.md).
- [Calculate virial coefficients and the Boyle temperature](docs/guide/virial-coefficients-and-boyle-temperature.md).
- [Evaluate the Helmholtz energy and its derivatives](docs/guide/helmholtz-energy-and-derivatives.md).

## Function index

[src/lib.rs](src/lib.rs) re-exports these 16 numerical functions.
Each function returns `Result<value, Error>`. Coefficients and reduced variables are dimensionless.
`delta = rho / rho_red` and `tau = t_red / T`.
`Derivs` holds the reduced energy and its plain first and second partial derivatives. All are dimensionless.
The [specifications](spec/) give the methods and the input domains.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `alpha0` | Ideal reduced Helmholtz `Derivs` (dimensionless) | `Ideal`, delta, tau (dimensionless) | Logarithm, power and stable Planck-Einstein terms. |
| `alphar` | Total residual `Derivs` (dimensionless) | `Residual`, delta, tau (dimensionless) | Sum of the power, Gaussian and non-analytic parts. |
| `power_terms` | Residual `Derivs` (dimensionless) | `PowerTerm` slice, delta, tau (dimensionless) | Polynomial or exponential damping terms. |
| `gauss_terms` | Residual `Derivs` (dimensionless) | `GaussTerm` slice, delta, tau (dimensionless) | Gaussian bell-shaped terms. |
| `nonanalytic_terms` | Residual `Derivs` (dimensionless) | `NonAnalyticTerm` slice, delta, tau (dimensionless) | Critical-region form. Delta = 0 gives `NoValue`. |
| `state` | `State`: p (Pa); u, h, a, g (J/mol); s, cv, cp (J/(mol K)); w (m/s); z, ln_phi (dimensionless); dp_drho (Pa m³/mol), dp_dt (Pa/K) | `Fluid`, T (K), rho (mol/m³) | Pressure, energies, entropy, heat capacities, sound speed and log fugacity coefficient. |
| `density_pt` | Density (mol/m³) | `Fluid`, p (Pa), T (K), `Phase` | Newton iteration. `Stable` selects the least Gibbs energy, vapor on a tie. |
| `flash_pt` | `PtFlash`: density (mol/m³), phase, full `State` (units above) | `Fluid`, p (Pa), T (K) | Stable single-phase root. No two-phase quality. |
| `saturation_t` | `Saturation`: p (Pa), liquid and vapor densities (mol/m³), iterations (count) | `Fluid`, T (K), initial liquid and vapor densities (mol/m³) | Akasaka (2008) Newton form. You supply the start values. |
| `saturation_p` | `SaturationP`: T (K), liquid and vapor densities (mol/m³), iterations (count) | `Fluid`, p (Pa), initial T (K), initial densities (mol/m³) | Newton iteration with Cramer's rule and step halving. |
| `ancillary_pressure` | Vapor pressure (Pa) | Terms, Tc (K), pc (Pa), T (K) | Fit: ln(p/pc) = (Tc/T) sum n theta^t. |
| `ancillary_liquid_density` | Saturated liquid density (mol/m³) | Terms, Tc (K), rhoc (mol/m³), T (K) | Fit: rho/rhoc = 1 + sum n theta^t. |
| `ancillary_vapor_density` | Saturated vapor density (mol/m³) | Terms, Tc (K), rhoc (mol/m³), T (K) | Fit: ln(rho/rhoc) = sum n theta^t. |
| `virial_b` | Second virial coefficient B (m³/mol) | `Fluid`, T (K) | alphar_delta at zero density, divided by rho_red. |
| `virial_c` | Third virial coefficient C (m⁶/mol²) | `Fluid`, T (K) | alphar_delta_delta at zero density, divided by rho_red². |
| `boyle_temperature` | Boyle temperature (K) | `Fluid`, lower and upper T (K) | Bisection on B(T) = 0. It needs a sign change or a zero endpoint. |

## Errors and input rules

The non-exhaustive [Error](src/error.rs) enum has these variants:

- `InvalidInput { name, reason }`: an input is not finite or is outside its domain. The check reports the first bad argument or coefficient field.
- `NoValue { reason }`: an output is not finite. `state` also rejects mechanical instability, and a pressure or squared sound speed that is not positive. Residual evaluation rejects non-analytic Delta = 0. `density_pt` rejects branch roots that are not available. `boyle_temperature` rejects a bracket without a sign change or a zero endpoint. Callers, such as flash and saturation, pass these errors on.
- `NoConvergence { reason }`: the saturation iteration fails its stop rule, leaves its permitted region or finds a rejected trivial solution. When the iterations of both density branches fail, the result is `NoValue`.

Input rules:

- `Fluid::check` requires finite positive constants and `rho_max > rho_crit`. Then it checks the ideal and residual coefficients.
- `Ideal::check` and `Residual::check` apply the term rules in [src/fluid.rs](src/fluid.rs).
- `alpha0` needs delta > 0 and tau > 0. The residual functions accept delta = 0 and need tau > 0.
- State, density, flash and virial inputs need a positive finite temperature, density or pressure.
- Saturation at T needs 0 < T < Tc. Saturation at p needs 0 < p < pc and 0 < initial T < Tc.
- Both saturation functions need positive initial densities, with liquid > vapor.
- Ancillary equations need 0 < T <= Tc and positive term exponents.
- The Boyle temperature needs 0 < lower T < upper T.
- The density solvers keep roots in (0, rho_max].
- The mathematical checks do not prove that an equation of state is valid for a real fluid. You must make sure of this.

## Number types

All functions support `f32` and `f64` through the sealed `Float` trait. Use the same type for the constants and the slices.
The library allocates nothing and borrows the coefficient slices.
Transcendental operations use `libm`. [PLAN.md](PLAN.md) gives the solver limits and the scope cuts.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 16 functions.
It has 3,390 f64 rows (77 expected errors, 2,845 X comparisons) and 3,295 f32 rows (77 expected errors, 2,762 X comparisons).

- Route O replays a 60-digit mpmath oracle. Route S checks the oracle independently at 110 digits. The rows include expected errors.
- Route X uses numpy/scipy float64 textbook forms of the same mathematics. `flash_pt` has no direct X rows, but the tests check its component functions.
- Route P tests identities, limits and monotonicity. The report does not count these property tests.
- The bounds are `k * eps * scale`, where the scale includes term magnitudes or propagated solver noise. The worst errors are not relative errors or ULPs.
- All measurements use made-up coefficients. They show no accuracy for a real fluid. [PLAN.md](PLAN.md) defines the routes and the limits.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathhelmholtz`). Status: complete, not yet published. See [docs/python.md](docs/python.md).
The package `python/pyrmathhelmholtz/` calls the C library through `ctypes` (standard library only), with the bits of the Rust result.
The PyPI package is `pyrmathhelmholtz` (platform wheels with the C library inside: `pip install pyrmathhelmholtz`); see [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library for C, a thin layer over this crate with the bits of the Rust result. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper for Node and browsers. Status: complete, not yet published. Install it from npm with `npm install @ricemath/helmholtz`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `helmholtz`, standard library only). Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Helmholtz`, uses FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module for Excel. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows (a native XLL add-in). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (package `ricemath.helmholtz`; functions `ricemath.helmholtz.*` call the C library through a MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these sources with `read: none`. The book and paper locators are `missing`.
The method names describe the implemented forms. They do not state verified conformance to a publication or a standard.

- Span, R., *Multiparameter Equations of State* (2000): ideal Planck-Einstein terms and state relations.
- Span, R. and Wagner, W. (2003), *Equations of state for technical applications I–III*: residual term forms.
- Wagner, W. and Pruss, A. (2002), IAPWS-95 formulation: non-analytic term form. The crate includes no IAPWS-95 fluid data.
- Akasaka, R. (2008), *A reliable and useful method to determine the saturation state from Helmholtz energy equations of state*: saturation at T.
- Textbook pressure-root Newton iteration, Newton saturation equations, least-Gibbs-energy flash, virial expansion and recalled ancillary forms: no source text read; locators `missing`.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1: reference values only. The recorded locator is “route O, S and X values only”. No package source code was read.

[PROVENANCE.md](PROVENANCE.md) records the licences and the unread upstream sources. [NOTICE](NOTICE) records third-party material.
Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
