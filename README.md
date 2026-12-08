# ricemath-helmholtz

Compute pure-fluid thermodynamic properties in molar SI units with a multiparameter Helmholtz equation of state in Rust, for engineers and scientists using Planck-Einstein terms and Akasaka saturation iteration.

Fluid coefficients are caller inputs. This crate ships no water, CO2, refrigerant or other real-fluid data.

## What you can compute

Browse the [how-to guide index](docs/guide/index.md), including “Which function do I need?”, or choose a task below.

- [Compute pressure, energy and heat capacities from temperature and density](docs/guide/state-from-temperature-and-density.md).
- [Compute density and flash from pressure and temperature](docs/guide/density-and-flash-from-pressure-and-temperature.md).
- [Compute vapor-liquid saturation at temperature or pressure](docs/guide/saturation-from-temperature-or-pressure.md).
- [Estimate vapor pressure and saturated densities with ancillary equations](docs/guide/vapor-pressure-and-saturated-densities.md).
- [Compute virial coefficients and Boyle temperature](docs/guide/virial-coefficients-and-boyle-temperature.md).
- [Evaluate Helmholtz energy and its derivatives](docs/guide/helmholtz-energy-and-derivatives.md).

## Install and compute a state

Release 0.1.0 is ready for owner publication; it is not published. Use a local checkout dependency now:

```toml
[dependencies]
ricemath-helmholtz = { path = "/path/to/ricemath-helmholtz" }
```

This example computes a state from temperature (K) and molar density (mol/m³).
It uses a synthetic ideal gas with empty residual terms, not a real-fluid model.
Replace the constants and coefficient slices with your own consistent fluid data.
The body runs in `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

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

## Function index

These are all 16 numerical functions re-exported by [src/lib.rs](src/lib.rs).
Each returns `Result<value, Error>`. Coefficients and reduced variables are dimensionless.
`delta = rho / rho_red` and `tau = t_red / T`.
`Derivs` contains reduced energy and its plain first and second partial derivatives, all dimensionless.
Methods and input domains are specified in [spec/](spec/).

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `alpha0` | Ideal reduced Helmholtz `Derivs` (dimensionless) | `Ideal`, delta, tau (dimensionless) | Logarithm, power and stable Planck-Einstein terms. |
| `alphar` | Total residual `Derivs` (dimensionless) | `Residual`, delta, tau (dimensionless) | Sum of power, Gaussian and non-analytic contributions. |
| `power_terms` | Residual `Derivs` (dimensionless) | `PowerTerm` slice, delta, tau (dimensionless) | Polynomial or exponential damping terms. |
| `gauss_terms` | Residual `Derivs` (dimensionless) | `GaussTerm` slice, delta, tau (dimensionless) | Gaussian bell-shaped terms. |
| `nonanalytic_terms` | Residual `Derivs` (dimensionless) | `NonAnalyticTerm` slice, delta, tau (dimensionless) | Critical-region form; Delta = 0 gives `NoValue`. |
| `state` | `State`: p (Pa); u, h, a, g (J/mol); s, cv, cp (J/(mol K)); w (m/s); z, ln_phi (dimensionless); dp_drho (Pa m³/mol), dp_dt (Pa/K) | `Fluid`, T (K), rho (mol/m³) | Pressure, energies, entropy, heat capacities, sound speed and log fugacity coefficient. |
| `density_pt` | Density (mol/m³) | `Fluid`, p (Pa), T (K), `Phase` | Newton iteration; `Stable` selects least Gibbs energy, vapor on a tie. |
| `flash_pt` | `PtFlash`: density (mol/m³), phase, full `State` (units above) | `Fluid`, p (Pa), T (K) | Stable single-phase root; no two-phase quality. |
| `saturation_t` | `Saturation`: p (Pa), liquid and vapor densities (mol/m³), iterations (count) | `Fluid`, T (K), initial liquid and vapor densities (mol/m³) | Akasaka (2008) Newton form; caller supplies starts. |
| `saturation_p` | `SaturationP`: T (K), liquid and vapor densities (mol/m³), iterations (count) | `Fluid`, p (Pa), initial T (K), initial densities (mol/m³) | Newton iteration with Cramer's rule and step halving. |
| `ancillary_pressure` | Vapor pressure (Pa) | Terms, Tc (K), pc (Pa), T (K) | Fit: ln(p/pc) = (Tc/T) sum n theta^t. |
| `ancillary_liquid_density` | Saturated liquid density (mol/m³) | Terms, Tc (K), rhoc (mol/m³), T (K) | Fit: rho/rhoc = 1 + sum n theta^t. |
| `ancillary_vapor_density` | Saturated vapor density (mol/m³) | Terms, Tc (K), rhoc (mol/m³), T (K) | Fit: ln(rho/rhoc) = sum n theta^t. |
| `virial_b` | Second virial coefficient B (m³/mol) | `Fluid`, T (K) | alphar_delta at zero density, divided by rho_red. |
| `virial_c` | Third virial coefficient C (m⁶/mol²) | `Fluid`, T (K) | alphar_delta_delta at zero density, divided by rho_red². |
| `boyle_temperature` | Boyle temperature (K) | `Fluid`, lower and upper T (K) | Bisection on B(T) = 0; needs a sign change or zero endpoint. |

## Errors and input rules

The non-exhaustive [Error](src/error.rs) enum distinguishes these outcomes:

- `InvalidInput { name, reason }`: non-finite inputs or a domain violation. Checks report the first bad argument or coefficient field.
- `NoValue { reason }`: non-finite output; `state` also rejects mechanical instability, nonpositive pressure or squared sound speed. Residual evaluation rejects non-analytic Delta = 0. `density_pt` rejects unavailable branch roots; `boyle_temperature` rejects a bracket without a sign change or zero endpoint. Errors propagate through callers, including flash and saturation.
- `NoConvergence { reason }`: saturation iteration fails its stop rule, leaves its admissible region or reaches a rejected trivial solution. Failed density branch iterations instead yield `NoValue` if neither branch succeeds.

`Fluid::check` requires finite positive constants and `rho_max > rho_crit`, then checks ideal and residual coefficients.
`Ideal::check` and `Residual::check` validate the term rules in [src/fluid.rs](src/fluid.rs).
`alpha0` needs delta > 0 and tau > 0; residual functions accept delta = 0 and need tau > 0.
State, density, flash and virial inputs require positive finite temperature, density or pressure where supplied.
Saturation at T requires 0 < T < Tc; saturation at p requires 0 < p < pc and 0 < initial T < Tc.
Both need positive initial densities with liquid > vapor. Ancillaries require 0 < T <= Tc and positive term exponents.
Boyle temperature requires 0 < lower T < upper T. Density solvers restrict roots to (0, rho_max].
Equation-of-state validity for a real fluid remains the caller's responsibility; mathematical checks do not certify it.

All functions support `f32` and `f64` through the sealed `Float` trait. Use consistent types for constants and slices.
For `no_std`, add `default-features = false` to the dependency. The library allocates nothing and borrows coefficient slices.
Transcendental operations use `libm`. See [PLAN.md](PLAN.md) for solver limits and scope cuts.

## Accuracy and validation

The [validation report](docs/validation-report.json) totals 3,390 f64 rows (77 expected errors, 2,845 X comparisons) and 3,295 f32 rows (77 expected errors, 2,762 X comparisons) across 16 functions.
Route O replays a 60-digit mpmath oracle, checked by independent route S at 110 digits; rows include expected errors.
Route X uses numpy/scipy float64 textbook forms of the same mathematics; `flash_pt` has no direct X rows, but its component functions are checked.
Route P tests identities, limits and monotonicity; the report does not count these property tests.
Bounds use `k * eps * scale`, including term magnitudes or propagated solver noise; worst errors are not relative errors or ULPs.
All measurements use made-up coefficients and establish no real-fluid accuracy; [PLAN.md](PLAN.md) defines the routes and limitations.

## C library

The C library `capi/` gives every function to C with the bits of the Rust result; fluids are caller data in C structs, also without `std`.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The WebAssembly module and JavaScript wrapper in `wasm/` provide named functions in f64 and f32 for Node and browsers.
The package is private and not published; build and run the example from the checkout as described in [docs/wasm.md](docs/wasm.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

A pure Go port of every function is in `go/` (package `helmholtz`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## Python

The package `python/pyrmathhelmholtz/` calls the C library through `ctypes` (standard library only), with the bits of the Rust result.
The PyPI package is `pyrmathhelmholtz` (platform wheels with the C library inside: `pip install pyrmathhelmholtz`); see [docs/python.md](docs/python.md).
The Perl binding `Math::RiceMath::Helmholtz` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).
- The MATLAB and Octave functions `ricemath.helmholtz.*` call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these sources with `read: none`; book and paper locators are `missing`.
Method names describe implemented forms, not verified conformance to a publication or standard.

- Span, R., *Multiparameter Equations of State* (2000): ideal Planck-Einstein terms and state relations.
- Span, R. and Wagner, W. (2003), *Equations of state for technical applications I–III*: residual term forms.
- Wagner, W. and Pruss, A. (2002), IAPWS-95 formulation: non-analytic term form; no IAPWS-95 fluid data are included.
- Akasaka, R. (2008), *A reliable and useful method to determine the saturation state from Helmholtz energy equations of state*: saturation at T.
- Textbook pressure-root Newton iteration, Newton saturation equations, least-Gibbs-energy flash, virial expansion and recalled ancillary forms: no source text read; locators `missing`.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1: reference values only; recorded locator is “route O, S and X values only”; no package source code read.

[PROVENANCE.md](PROVENANCE.md) records licences and unread upstream sources; [NOTICE](NOTICE) records third-party material.
Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
