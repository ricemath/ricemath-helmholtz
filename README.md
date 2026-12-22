# ricemath-helmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

This Rust crate calculates the thermodynamic properties of a pure fluid.
It uses a multiparameter Helmholtz equation of state, with Planck-Einstein terms and the Akasaka saturation iteration.
All values are in molar SI units.
You supply the fluid coefficients. The crate contains no data for water, CO2, refrigerants or other real fluids.

- `no_std`: the `std` feature is optional.
- No allocation: the crate borrows the coefficient slices.
- No unsafe code: the crate uses `#![forbid(unsafe_code)]`.
- `f32` and `f64` through the sealed `Float` trait.
- The same bits on every platform: transcendental operations use `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-helmholtz
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-helmholtz = "0.1"
```

- Versions: the releases 0.1.0, 0.1.1 and 0.1.2 are on crates.io. The crate needs Rust 1.85 or later (edition 2024).
- Platforms: the crate has no platform-specific code. It works on every platform that Rust supports, with or without the standard library.
- `no_std`: add `default-features = false` to the dependency.
- Feature `simd`: add `features = ["simd"]` to the dependency, or run `cargo build --features simd`. It is off by default. It adds vector kernels (AVX2 on x86-64, NEON on ARM64) for the batch functions. Results have the same bits as the sca <<cut 175 chars by kit>>
- Import: `use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};`
- Other functions live in the modules `ancillary`, `density`, `flash`, `fluid`, `ideal`, `residual`, `saturation`, `saturation_p`, `state` and `virial`. Each module name is also a path: `use ricemath_helmholtz::flash::flash_ph;`.

The same library is also in other languages. The Languages line above links to each page.

- Python: `pip install pyrmathhelmholtz` (PyPI, release 0.1.1).
- JavaScript and TypeScript: `npm install @ricemath/helmholtz` (npm, release 0.1.1). See [docs/wasm.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/helmholtz@latest`. See the [Go reference](https://pkg.go.dev/ricemath.com/helmholtz) and [Go guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/go.md).
- Perl: `cpanm Math::RiceMath::Helmholtz` (CPAN). See [docs/perl.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md).
- C, MATLAB and Octave, and Excel: they are in this repository and in no package registry. Build from a checkout: see [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricema <<cut 132 chars by kit>>

## Quick start

This program gets a result. It uses a synthetic ideal gas with empty residual terms.
It is not a real-fluid model. Replace the constants and the coefficient slices with your own consistent fluid data.
The input is a temperature (K) and a molar density (mol/m³).

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};

fn main() -> Result<(), Error> {
    // A synthetic ideal gas with no residual terms.
    // It is not a real fluid.
    let ideal = Ideal {
        a1: 0.0_f64,
        a2: 0.0,
        c: 2.5,
        power: &[],
        planck: &[],
    };
    let residual = Residual {
        power: &[],
        gauss: &[],
        nonanalytic: &[],
    };
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.028,
        t_crit: 300.0,
        p_crit: 1e6,
        rho_crit: 1000.0,
        rho_max: 5000.0,
        ideal,
        residual,
    };
    // T = 300 K, rho = 1 mol/m^3
    let point = state(&fluid, 300.0, 1.0)?;
    println!(
        "p = {} Pa, cp = {} J/(mol K), w = {} m/s",
        point.p,
        point.cp,
        point.w,
    );
    Ok(())
}
```

The program prints:

```text
p = 2494.2 Pa, cp = 29.099 J/(mol K), w = 353.14303051313357 m/s
```

This program shows an error. A negative temperature is outside the limits.

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};

fn main() -> Result<(), Error> {
    // A synthetic ideal gas with no residual terms.
    // It is not a real fluid.
    let ideal = Ideal {
        a1: 0.0_f64,
        a2: 0.0,
        c: 2.5,
        power: &[],
        planck: &[],
    };
    let residual = Residual {
        power: &[],
        gauss: &[],
        nonanalytic: &[],
    };
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.028,
        t_crit: 300.0,
        p_crit: 1e6,
        rho_crit: 1000.0,
        rho_max: 5000.0,
        ideal,
        residual,
    };
    // A negative temperature is outside the limits,
    // so the call gives an error.
    match state(&fluid, -5.0, 1.0) {
        Ok(point) => println!("p = {} Pa", point.p),
        Err(error) => println!("error: {error:?}"),
    }
    Ok(())
}
```

The program prints:

```text
error: InvalidInput { name: "t", reason: "must be finite and greater than 0" }
```

The tests `readme_quick_start_programs` and `readme_quick_start_block_1` in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-helmholtz/blob/main/tests/doc_examples.rs) run this code.

## Functions

Each function returns `Result<value, Error>`, except the small helper methods of `Derivs`. Coefficients and reduced variables have no unit.
`delta = rho / rho_red` and `tau = t_red / T`.
`Derivs` holds the reduced energy and its first and second partial derivatives. All are dimensionless.
Every function works with `f32` and `f64`. The sections show `T`, the number type, in the call.
The [specifications](https://github.com/ricemath/ricemath-helmholtz/blob/main/spec/) give the methods and the input domains.

To choose a function, use the [how-to guide index](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/index.md). Or select a task:

- [Calculate pressure, energy and heat capacities from temperature and density](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/state-from-temperature-and-density.md).
- [Calculate density and flash from pressure and temperature](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/density-and-flash-from-pressure-and-temperature.md).
- [Calculate vapor-liquid saturation at temperature or pressure](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/saturation-from-temperature-or-pressure.md).
- [Estimate vapor pressure and saturated densities with ancillary equations](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/vapor-pressure-and-saturated-densities.md).
- [Calculate virial coefficients and the Boyle temperature](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/virial-coefficients-and-boyle-temperature.md).
- [Evaluate the Helmholtz energy and its derivatives](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/helmholtz-energy-and-derivatives.md).

Index of the functions:

- [`Ideal::check`](#idealcheck): Checks whether your ideal-gas model has valid numbers.
- [`Residual::check`](#residualcheck): Checks whether your model for molecular interactions has valid numbers.
- [`Fluid::check`](#fluidcheck): Checks all of the data that you supply for a substance.
- [`Derivs::zero`](#derivszero): Makes an empty set of energy contributions.
- [`Derivs::plus`](#derivsplus): Combines two contributions to energy and its rates of change.
- [`Derivs::to_array`](#derivsto_array): Puts the six energy values into a fixed list.
- [`alpha0`](#alpha0): Finds the ideal-gas part of a substance model and how it changes.
- [`alphar`](#alphar): Finds the energy change caused by interactions between molecules.
- [`power_terms`](#power_terms): Finds the contribution of power terms to energy and its rates of change.
- [`gauss_terms`](#gauss_terms): Finds the contribution of bell-shaped terms to energy and its rates of change.
- [`nonanalytic_terms`](#nonanalytic_terms): Finds the contribution of critical-region terms to energy and its rates of change.
- [`double_exp_terms`](#double_exp_terms): Finds the contribution of density- and temperature-damped terms to energy and its rates of change.
- [`sinh_cosh_terms`](#sinh_cosh_terms): Finds extra ideal-gas energy terms used by some substance models.
- [`state`](#state): Finds pressure and other properties when you know temperature and density.
- [`state_derived`](#state_derived): Finds how a substance responds to changes in temperature and pressure.
- [`State::to_array`](#stateto_array): Puts a set of state properties into a fixed list.
- [`StateDerived::to_array`](#statederivedto_array): Puts the six response properties into a fixed list.
- [`density_pt`](#density_pt): Finds how much substance fits in a unit of space at a known pressure and temperature.
- [`spinodal_densities`](#spinodal_densities): Finds the density limits of the region where a uniform fluid loses mechanical stability.
- [`flash_pt`](#flash_pt): Finds the stable state when you know pressure and temperature.
- [`saturation_t`](#saturation_t): Finds the pressure at which a liquid boils at a given temperature.
- [`saturation_p`](#saturation_p): Finds the boiling temperature at a given pressure.
- [`vaporization`](#vaporization): Finds the heat needed to turn liquid into vapor at its boiling point.
- [`saturation_slopes`](#saturation_slopes): Finds how liquid and vapor properties change as the boiling temperature changes.
- [`flash_ph`](#flash_ph): Finds temperature and density from pressure and enthalpy.
- [`flash_ps`](#flash_ps): Finds temperature and density from pressure and entropy.
- [`flash_tq`](#flash_tq): Finds the properties of a boiling mixture when you know its temperature and vapor amount.
- [`flash_pq`](#flash_pq): Finds the properties of a boiling mixture when you know its pressure and vapor amount.
- [`flash_trho`](#flash_trho): Finds whether a given amount of fluid in a fixed space splits into liquid and vapor.
- [`ancillary_pressure`](#ancillary_pressure): Estimates boiling pressure from your fitted coefficients.
- [`ancillary_liquid_density`](#ancillary_liquid_density): Estimates boiling liquid density from your fitted coefficients.
- [`ancillary_vapor_density`](#ancillary_vapor_density): Estimates boiling vapor density from your fitted coefficients.
- [`ancillary_pressure_dt`](#ancillary_pressure_dt): Finds how a fitted boiling pressure changes with temperature.
- [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt): Finds how a fitted boiling liquid density changes with temperature.
- [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt): Finds how a fitted boiling vapor density changes with temperature.
- [`surface_tension`](#surface_tension): Estimates the force along a liquid surface from your fitted data.
- [`surface_tension_dt`](#surface_tension_dt): Finds how surface tension changes as temperature rises.
- [`ancillary_temperature`](#ancillary_temperature): Finds a boiling temperature from a fitted pressure curve.
- [`saturation_p_from_ancillary`](#saturation_p_from_ancillary): Finds a boiling state at a known pressure with fitted curves to supply the starting values.
- [`virial_b`](#virial_b): Finds the first correction to ideal-gas behavior as density rises.
- [`virial_c`](#virial_c): Finds the next correctio
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 94177 bytes)
