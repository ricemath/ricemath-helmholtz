# ricemath-helmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The EOS engine includes no data for real substances. The Rust water transport functions use
the IAPWS viscosity and conductivity correlations, with density and EOS properties from the caller.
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
- No unsafe code in the default build: the crate forbids it with `#![forbid(unsafe_code)]`. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. With that feature, the crate denies unsafe code everywhere else.
- `f32` and `f64` through the sealed `Float` trait.
- The same bits on every platform: transcendental operations use `libm`.

## Install

Worked calculations: [Worked examples](docs/pages/examples.md).

Run this command in your project:

```sh
cargo add ricemath-helmholtz
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-helmholtz = "0.1"
```

- Versions: the releases are on crates.io. The crate needs Rust 1.85 or later (edition 2024).
- Platforms: the crate has no platform-specific code. It works on every platform that Rust supports, with or without the standard library.
- `no_std`: add `default-features = false` to the dependency.
- Feature `simd`: add `features = ["simd"]` to the dependency, or run `cargo build --features simd`. It is off by default. It adds vector kernels (AVX2 on x86-64, NEON on ARM64) for the batch functions. Results have the same bits as the scalar functions. The gain depends on the processor and can be less than 1: see [docs/benchmarks.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/benchmarks.md).
- Import: `use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};`
- Other functions live in the modules `ancillary`, `density`, `flash`, `fluid`, `ideal`, `residual`, `saturation`, `saturation_p`, `state` and `virial`. Each module name is also a path: `use ricemath_helmholtz::flash::flash_ph;`.

The same library is also in other languages. The Languages line above links to each page.

- Python: `pip install pyrmathhelmholtz` (PyPI).
- JavaScript and TypeScript: `npm install @ricemath/helmholtz` (npm). See [docs/wasm.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/helmholtz@latest`. See the [Go reference](https://pkg.go.dev/ricemath.com/helmholtz) and [Go guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/go.md).
- Perl: `cpanm Math::RiceMath::Helmholtz` (CPAN). See [docs/perl.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md).
- C, MATLAB and Octave, and Excel: they are in this repository and in no package registry. Build from a checkout: see [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) and [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md).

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
- [`virial_c`](#virial_c): Finds the next correction to ideal-gas behavior at low density.
- [`virial_b_dt`](#virial_b_dt): Finds how the first low-density gas correction changes with temperature.
- [`joule_thomson_zero_density`](#joule_thomson_zero_density): Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy.
- [`boyle_temperature`](#boyle_temperature): Finds a temperature where the first low-density correction to ideal-gas behavior is zero.
- [`joule_thomson_inversion_zero_density`](#joule_thomson_inversion_zero_density): Finds where a very dilute gas changes between cooling and warming during a pressure drop.

All examples use this setup. It makes a synthetic fluid with made-up coefficients. It is not a real fluid.
Put the setup at the start of `main`. Then add the example line.
The tests `readme_function_examples_print_the_documented_results` and `readme_function_sections_match_the_functions` in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-helmholtz/blob/main/tests/doc_examples.rs) run each example and compare its printed result with the block in this page.

```rust
use ricemath_helmholtz::{
    ancillary::*,
    density::*,
    flash::*,
    fluid::*,
    ideal::*,
    residual::*,
    saturation::*,
    saturation_p::*,
    state::*,
    virial::*,
    *,
};
// Made-up coefficients, not a real fluid.
// T in K, density in mol/m^3, p in Pa.
let term = |n, d, t| PowerTerm { n, d, t, l: 0, gamma: 0.0 };
let power = [term(-1.0_f64, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
let virial_power = [term(-1.0_f64, 1, 1.0), term(0.5, 1, 0.0)];
let gauss = [GaussTerm {
    n: 0.1_f64,
    d: 1,
    t: 1.0,
    eta: 1.0,
    beta: 1.0,
    gamma: 1.0,
    epsilon: 1.0,
}];
let nonanalytic = [NonAnalyticTerm {
    n: 0.1_f64,
    a: 3.5,
    b: 0.85,
    beta: 0.3,
    big_a: 0.32,
    big_b: 0.2,
    big_c: 28.0,
    big_d: 700.0,
}];
let double_exp = [DoubleExpTerm {
    n: 0.1_f64,
    d: 1,
    t: 1.0,
    ld: 1,
    gd: 1.0,
    lt: 1,
    gt: 1.0,
}];
let planck = [PlanckEinstein { v: 1.0_f64, theta: 2.0 }];
let ideal = Ideal {
    a1: 0.0_f64,
    a2: 0.0,
    c: 2.5,
    power: &[],
    planck: &[],
};
let fluid = Fluid {
    t_red: 300.0,
    rho_red: 1000.0,
    r: 8.314,
    molar_mass: 0.03,
    t_crit: 300.0,
    p_crit: 831_400.0,
    rho_crit: 1000.0,
    rho_max: 4000.0,
    ideal,
    residual: Residual {
        power: &power,
        gauss: &[],
        nonanalytic: &[],
    },
};
let virial_fluid = Fluid {
    residual: Residual {
        power: &virial_power,
        gauss: &[],
        nonanalytic: &[],
    },
    ..fluid
};
let p_terms = [AncillaryTerm { n: -4.05_f64, t: 1.0 }];
let l_terms = [AncillaryTerm { n: 3.24_f64, t: 0.5 }];
let v_terms = [AncillaryTerm { n: -3.11_f64, t: 0.5 }];
let s_terms = [AncillaryTerm { n: 0.05_f64, t: 1.2 }];
```

### `Ideal::check`

- **In plain words:** Checks whether your ideal-gas model has valid numbers. Use this before you use a new set of coefficients.

- **Call:**

  ```rust
  pub fn check(&self) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`-`, no unit): ideal coefficients without units, with the shared ideal input rules.

- **Result:** `Ok(())` if every field passes.


  - `Ideal` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `a1` | `T` | The constant `a1` (it sets the reference of the entropy). |
    | `a2` | `T` | The coefficient `a2` of `tau` (it sets the reference of the energy). |
    | `c` | `T` | The coefficient `c` of `ln(tau)` (`c + 1` is `cp0 / R` without the other terms). |
    | `power` | `&'a [IdealPower<T>]` | The power terms. |
    | `planck` | `&'a [PlanckEinstein<T>]` | The Planck-Einstein terms. |

  - `IdealPower` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | The coefficient `n` (finite). |
    | `t` | `T` | The exponent `t` (finite, any sign). |

  - `PlanckEinstein` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `v` | `T` | The coefficient `v` (finite). |
    | `theta` | `T` | The reduced characteristic temperature `theta` (finite, greater than 0). |
- **Errors:**
  - Cause: A field breaks the ideal rules; returns `InvalidInput` with its name.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", fluid.ideal.check());
  ```

  ```text
  Ok(())
  ```

- **Method:** Checks constants, then power terms, then Planck-Einstein terms in list order.

### `Residual::check`

- **In plain words:** Checks whether your model for molecular interactions has valid numbers. Use this to catch bad coefficients before a calculation.

- **Call:**

  ```rust
  pub fn check(&self) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`-`, no unit): residual coefficients without units, with the shared residual input rules.

- **Result:** `Ok(())` if every field passes.


  - `Residual` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `power` | `&'a [PowerTerm<T>]` | The polynomial and exponential terms. |
    | `gauss` | `&'a [GaussTerm<T>]` | The Gaussian bell-shaped terms. |
    | `nonanalytic` | `&'a [NonAnalyticTerm<T>]` | The non-analytic terms. |

  - `PowerTerm` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | The coefficient `n` (finite). |
    | `d` | `u32` | The density exponent `d` (at least 1, at most 64). |
    | `t` | `T` | The temperature exponent `t` (finite). |
    | `l` | `u32` | The exponent `l` of the exponential (0: no exponential; at most 64). |
    | `gamma` | `T` | The factor `gamma` of the exponential (finite and greater than 0 when `l >= 1`; not used when `l = 0`). |

  - `GaussTerm` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | The coefficient `n` (finite). |
    | `d` | `u32` | The density exponent `d` (at least 1, at most 64). |
    | `t` | `T` | The temperature exponent `t` (finite). |
    | `eta` | `T` | `eta` (finite, at least 0). |
    | `beta` | `T` | `beta` (finite, at least 0). |
    | `gamma` | `T` | `gamma` (finite). |
    | `epsilon` | `T` | `epsilon` (finite). |

  - `NonAnalyticTerm` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | The coefficient `n` (finite). |
    | `a` | `T` | `a` (finite, at least 1). |
    | `b` | `T` | `b` (finite, greater than 0). |
    | `beta` | `T` | `beta` (greater than 0, at most 1/2). |
    | `big_a` | `T` | `A` (finite, greater than 0). |
    | `big_b` | `T` | `B` (finite, greater than 0). |
    | `big_c` | `T` | `C` (finite, greater than 0). |
    | `big_d` | `T` | `D` (finite, greater than 0). |
- **Errors:**
  - Cause: A field breaks the residual rules; returns `InvalidInput` with its name.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", fluid.residual.check());
  ```

  ```text
  Ok(())
  ```

- **Method:** Checks power, Gaussian and non-analytic terms in that order.

### `Fluid::check`

- **In plain words:** Checks all of the data that you supply for a substance. Use this when you load a new model.

- **Call:**

  ```rust
  pub fn check(&self) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`-`, no unit): the fluid constants and coefficients under the shared input rules.

- **Result:** `Ok(())` if the model passes the mathematical checks.


  - `Fluid` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `t_red` | `T` | The reducing temperature (`tau = t_red / T`). |
    | `rho_red` | `T` | The reducing density (`delta = rho / rho_red`). |
    | `r` | `T` | The molar gas constant of the equation of state, J/(mol K). |
    | `molar_mass` | `T` | The molar mass, kg/mol (only the speed of sound needs it). |
    | `t_crit` | `T` | The critical temperature of the equation of state. |
    | `p_crit` | `T` | The critical pressure of the equation of state. |
    | `rho_crit` | `T` | The critical density of the equation of state. |
    | `rho_max` | `T` | The largest density that a solver searches (greater than `rho_crit`). |
    | `ideal` | `Ideal<'a, T>` | The ideal-gas part. |
    | `residual` | `Residual<'a, T>` | The residual part. |
- **Errors:**
  - Cause: A constant is not finite and positive, `rho_max <= rho_crit`, or a coefficient fails its check; returns `InvalidInput`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", fluid.check());
  ```

  ```text
  Ok(())
  ```

- **Method:** Checks the eight constants, the density limit, the ideal part and the residual part in that order.

### `Derivs::zero`

- **In plain words:** Makes an empty set of energy contributions. Use it as a starting point when you add model terms.

- **Call:**

  ```rust
  pub fn zero() -> Self
  ```

- **Inputs:**

  - none (-, no unit): None; choose `f32` or `f64` as the number type.

- **Result:** A `Derivs` with six zeros, without units.


  - `Derivs` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `a` | `T` | `alpha`. |
    | `a_d` | `T` | `d alpha / d delta`. |
    | `a_t` | `T` | `d alpha / d tau`. |
    | `a_dd` | `T` | `d2 alpha / d delta2`. |
    | `a_dt` | `T` | `d2 alpha / d delta d tau`. |
    | `a_tt` | `T` | `d2 alpha / d tau2`. |
- **Errors:**
  - None. Never; this method does not return an error.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", Derivs::<f64>::zero());
  ```

  ```text
  Derivs { a: 0.0, a_d: 0.0, a_t: 0.0, a_dd: 0.0, a_dt: 0.0, a_tt: 0.0 }
  ```

- **Method:** Sets each field to zero.

### `Derivs::plus`

- **In plain words:** Combines two contributions to energy and its rates of change. Use it when both contributions describe the same conditions.

- **Call:**

  ```rust
  pub fn plus(self, other: Self) -> Self
  ```

- **Inputs:**

  - `self` (`Self`, no unit): derivative sets without units. Limits: any stored values are accepted.
  - `other` (`Self`, no unit): derivative sets without units. Limits: any stored values are accepted.

- **Result:** A `Derivs` with corresponding fields added.

- **Errors:**
  - None. It returns no error; NaN and overflow pass into the result.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      Derivs::<f64>::zero().plus(Derivs {
          a: 1.0,
          ..Derivs::zero()
      }),
  );
  ```

  ```text
  Derivs { a: 1.0, a_d: 0.0, a_t: 0.0, a_dd: 0.0, a_dt: 0.0, a_tt: 0.0 }
  ```

- **Method:** Adds each pair of corresponding fields.

### `Derivs::to_array`

- **In plain words:** Puts the six energy values into a fixed list. Use it to pass them to code that reads values in order.

- **Call:**

  ```rust
  pub fn to_array(self) -> [T; 6]
  ```

- **Inputs:**

  - `self` (`Self`, no unit): a derivative set without units. Limits: any stored values are accepted.

- **Result:** Six numbers in `a, a_d, a_t, a_dd, a_dt, a_tt` order, without units.

- **Errors:**
  - None. Never; values are copied without checks.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", Derivs { a: 1.0_f64, ..Derivs::zero() }.to_array());
  ```

  ```text
  [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
  ```

- **Method:** Copies fields in the stated order.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:**

  ```rust
  pub fn alpha0<T: Float>(
      ideal: &Ideal<'_, T>,
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `ideal` (`&Ideal<'_, T>`, no unit): coefficients with the shared ideal rules.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density > 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", alpha0(&fluid.ideal, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: -0.4548717310491329, a_d: 2.0, a_t: 2.2727272727272725, a_dd: -4.0, a_dt: 0.0, a_tt: -2.0661157024793386 })
  ```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:**

  ```rust
  pub fn alphar<T: Float>(
      res: &Residual<'_, T>,
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `res` (`&Residual<'_, T>`, no unit): coefficients with the shared residual rules.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density >= 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", alphar(&fluid.residual, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: -0.5083333333333334, a_d: -0.9333333333333335, a_t: -0.5, a_dd: 0.3333333333333333, a_dt: -1.0, a_tt: 0.0 })
  ```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:**

  ```rust
  pub fn power_terms<T: Float>(
      terms: &[PowerTerm<T>],
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `terms` (`&[PowerTerm<T>]`, no unit): a list with no units. Limits: finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density >= 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", power_terms(&power, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: -0.5083333333333334, a_d: -0.9333333333333335, a_t: -0.5, a_dd: 0.3333333333333333, a_dt: -1.0, a_tt: 0.0 })
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:**

  ```rust
  pub fn gauss_terms<T: Float>(
      terms: &[GaussTerm<T>],
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `terms` (`&[GaussTerm<T>]`, no unit): a list with no units. Limits: finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density >= 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", gauss_terms(&gauss, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: 0.04240783721919615, a_d: 0.12722351165758844, a_t: 0.03007101184633908, a_dd: 0.12722351165758844, a_dt: 0.09021303553901723, a_tt: -0.09854039266569578 })
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:**

  ```rust
  pub fn nonanalytic_terms<T: Float>(
      terms: &[NonAnalyticTerm<T>],
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `terms` (`&[NonAnalyticTerm<T>]`, no unit): a list with no units. Limits: finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density >= 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", nonanalytic_terms(&nonanalytic, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: 5.541387199831703e-10, a_d: 1.7155427224796315e-8, a_t: -6.724385753129317e-8, a_dd: 5.137132308175765e-7, a_dt: -2.0613903500684667e-6, a_tt: 7.308780376228468e-6 })
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:**

  ```rust
  pub fn double_exp_terms<T: Float>(
      terms: &[DoubleExpTerm<T>],
      delta: T,
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `terms` (`&[DoubleExpTerm<T>]`, no unit): a list with no units. Limits: finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`.
  - `delta` (`T`, no unit): reduced density. Limits: finite reduced density >= 0, without units.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.


  - `DoubleExpTerm` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | Finite coefficient. |
    | `d` | `u32` | Density power in `1..=64`. |
    | `t` | `T` | Finite temperature power. |
    | `ld` | `u32` | Density damping power in `1..=64`. |
    | `gd` | `T` | Finite positive density damping coefficient. |
    | `lt` | `u32` | Positive temperature damping power. |
    | `gt` | `T` | Finite positive temperature damping coefficient. |
- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", double_exp_terms(&double_exp, 0.5, 1.1));
  ```

  ```text
  Ok(Derivs { a: 0.011104308489706047, a_d: 0.011104308489706047, a_t: -0.0010094825899732774, a_dd: -0.03331292546911814, a_dt: -0.0010094825899732774, a_tt: -0.009085343309759492 })
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:**

  ```rust
  pub fn sinh_cosh_terms<T: Float>(
      sinh: &[PlanckEinstein<T>],
      cosh: &[PlanckEinstein<T>],
      tau: T,
  ) -> Result<Derivs<T>, Error>
  ```

- **Inputs:**

  - `sinh` (`&[PlanckEinstein<T>]`, no unit): lists of coefficients without units, each with `v` and positive `theta`. Limits: lists of coefficients without units, each with finite `v` and finite positive `theta`.
  - `cosh` (`&[PlanckEinstein<T>]`, no unit): lists of coefficients without units, each with `v` and positive `theta`. Limits: lists of coefficients without units, each with finite `v` and finite positive `theta`.
  - `tau` (`T`, no unit): reduced inverse temperature. Limits: finite reduced inverse temperature > 0, without units.

- **Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

- **Errors:**
  - Cause: An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", sinh_cosh_terms(&planck, &[], 1.1));
  ```

  ```text
  Ok(Derivs { a: 1.4944994903958917, a_d: 0.0, a_t: 2.049719786328942, a_dd: 0.0, a_dt: 0.0, a_tt: -0.2013512024683641 })
  ```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:**

  ```rust
  pub fn state<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      rho: T,
  ) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.
  - `rho` (`T`, unit mol/m³): molar density. Limits: finite molar density > 0 mol/m³ (no `rho_max` check here).

- **Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.


  - `State` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `p` | `T` | Pressure, `rho R T z`, in Pa. |
    | `z` | `T` | Compressibility factor, `1 + delta alphar_d`. |
    | `u` | `T` | Internal energy, `R T tau alpha_t`, in J/mol. |
    | `h` | `T` | Enthalpy, `R T (z + tau alpha_t)`, in J/mol. |
    | `s` | `T` | Entropy, `R (tau alpha_t - alpha)`, in J/(mol K). |
    | `a` | `T` | Helmholtz energy, `R T alpha`, in J/mol. |
    | `g` | `T` | Gibbs energy, `R T (alpha + z)`, in J/mol. |
    | `cv` | `T` | Isochoric heat capacity, `-R tau^2 alpha_tt`, in J/(mol K). |
    | `cp` | `T` | Isobaric heat capacity, `cv + R y^2 / dpr`, in J/(mol K). |
    | `w` | `T` | Speed of sound, `sqrt(R T / M (dpr - y^2 / ctt))`, in m/s. |
    | `dp_drho` | `T` | Isothermal pressure derivative, `R T dpr`. |
    | `dp_dt` | `T` | Isochoric pressure derivative, `rho R y`, in Pa/K. |
    | `ln_phi` | `T` | Log fugacity coefficient, `alphar + x1 - ln_1p(x1)`. |
- **Errors:**
  - Cause: A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", state(&fluid, 300.0, 500.0));
  ```

  ```text
  Ok(State { p: 727474.9999999999, z: 0.5833333333333333, u: 4988.4, h: 6443.3499999999985, s: 26.201408992508718, a: -2872.0226977526154, g: -1417.0726977526158, cv: 20.785, cp: 59.81461111111112, w: 244.57025802642295, dp_drho: 623.5499999999998, dp_dt: 4503.416666666666, ln_phi: -0.336003499267313 })
  ```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:**

  ```rust
  pub fn state_derived<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      rho: T,
  ) -> Result<StateDerived<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.
  - `rho` (`T`, unit mol/m³): molar density. Limits: finite molar density > 0 mol/m³ (no `rho_max` check here).

- **Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.


  - `StateDerived` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `kappa_t` | `T` | Isothermal compressibility, in 1/Pa. |
    | `alpha_p` | `T` | Isobaric thermal expansion coefficient, in 1/K. |
    | `mu_jt` | `T` | Joule-Thomson coefficient, in K/Pa. |
    | `kappa_s` | `T` | Isentropic compressibility, in 1/Pa. |
    | `gamma` | `T` | Heat capacity ratio, `cp / cv`. |
    | `kappa_isentropic` | `T` | Isentropic exponent, `rho M w^2 / p`. |
- **Errors:**
  - Cause: A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", state_derived(&fluid, 300.0, 500.0));
  ```

  ```text
  Ok(StateDerived { kappa_t: 3.2074412637318583e-6, alpha_p: 0.014444444444444446, mu_jt: 0.00011145548792890627, kappa_s: 1.1145548792890627e-6, gamma: 2.877777777777778, kappa_isentropic: 1.2333333333333334 })
  ```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `State::to_array`

- **In plain words:** Puts a set of state properties into a fixed list. Use it to pass results to code that reads values in order.

- **Call:**

  ```rust
  pub fn to_array(self) -> [T; 13]
  ```

- **Inputs:**

  - `self` (`Self`, no unit): any stored `State`. Limits: no value checks.

- **Result:** Thirteen values in `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` order; units are those of `state`.

- **Errors:**
  - None. Never; values are copied without checks.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", state(&fluid, 300.0, 500.0).map(|s| s.to_array()));
  ```

  ```text
  Ok([727474.9999999999, 0.5833333333333333, 4988.4, 6443.3499999999985, 26.201408992508718, -2872.0226977526154, -1417.0726977526158, 20.785, 59.81461111111112, 244.57025802642295, 623.5499999999998, 4503.416666666666, -0.336003499267313])
  ```

- **Method:** Copies the fields in the stated order.

### `StateDerived::to_array`

- **In plain words:** Puts the six response properties into a fixed list. Use it when your output code needs a fixed field order.

- **Call:**

  ```rust
  pub fn to_array(self) -> [T; 6]
  ```

- **Inputs:**

  - `self` (`Self`, no unit): any stored `StateDerived`. Limits: no value checks.

- **Result:** Six values in `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic` order; units are those of `state_derived`.

- **Errors:**
  - None. Never; values are copied without checks.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      state_derived(&fluid, 300.0, 500.0).map(|s| s.to_array()),
  );
  ```

  ```text
  Ok([3.2074412637318583e-6, 0.014444444444444446, 0.00011145548792890627, 1.1145548792890627e-6, 2.877777777777778, 1.2333333333333334])
  ```

- **Method:** Copies the fields in the stated order.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:**

  ```rust
  pub fn density_pt<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      t: T,
      phase: Phase,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure > 0 Pa.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.
  - `phase` (`Phase`, no unit): `Liquid`, `Vapor` or `Stable`, without units.

- **Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.


  - `Phase` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `Liquid` | `` | The mechanically stable root of largest density. |
    | `Vapor` | `` | The mechanically stable root of smallest density. |
    | `Stable` | `` | The mechanically stable root of least Gibbs energy (the vapor root on a tie). |
- **Errors:**
  - Cause: A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", density_pt(&fluid, 200_000.0, 300.0, Phase::Stable));
  ```

  ```text
  Ok(87.64290763598126)
  ```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:**

  ```rust
  pub fn spinodal_densities<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

- **Errors:**
  - Cause: A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", spinodal_densities(&fluid, 270.0));
  ```

  ```text
  Ok([626.7890062732583, 1595.4332159489634])
  ```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:**

  ```rust
  pub fn flash_pt<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      t: T,
  ) -> Result<PtFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure > 0 Pa.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.


  - `PtFlash` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `phase` | `FlashPhase` | The phase label. |
    | `rho` | `T` | The stable molar density, in mol/m^3. |
    | `state` | `State<T>` | The state at `(t, rho)`. |

  - `FlashPhase` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `Liquid` | `` | A density above `rho_crit`, outside the supercritical region. |
    | `Vapor` | `` | A density at or below `rho_crit`, outside the supercritical region. |
    | `Supercritical` | `` | Both `t > t_crit` and `p > p_crit`. |
- **Errors:**
  - Cause: The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", flash_pt(&fluid, 200_000.0, 300.0));
  ```

  ```text
  Ok(PtFlash { phase: Vapor, rho: 87.64290763598126, state: State { p: 200000.0, z: 0.9149175187836485, u: 6016.901059774335, h: 8298.888335124511, s: 41.014661170035055, a: -6287.49729123618, g: -4005.510015886004, cv: 20.785, cp: 30.82425374035971, w: 320.3621013431987, dp_drho: 2076.160766276192, dp_dt: 730.5288224250711, ln_phi: -0.08252381446689253 } })
  ```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:**

  ```rust
  pub fn critical_point<T: Float>(
      fluid: &Fluid<'_, T>,
      t0: T,
      rho0: T,
  ) -> Result<CriticalPoint<T>, Error>
  ```

- **Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

- **Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

- **Errors:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

- **Example:** see the Rust documentation of `critical::critical_point`.

- **Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:**

  ```rust
  pub fn saturation_t_from_ancillary<T: Float>(
      fluid: &Fluid<'_, T>,
      liquid: &[AncillaryTerm<T>],
      vapor: &[AncillaryTerm<T>],
      t: T,
  ) -> Result<Saturation<T>, Error>
  ```

- **Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

- **Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

- **Example:** see the Rust documentation of `critical::saturation_t_from_ancillary`.

- **Method:** Evaluates both density fits, then runs `saturation_t`.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:**

  ```rust
  pub fn saturation_t_from_spinodal<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<Saturation<T>, Error>
  ```

- **Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

- **Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

- **Example:** see the Rust documentation of `critical::saturation_t_from_spinodal`.

- **Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:**

  ```rust
  pub fn saturation_t<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<Saturation<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t < fluid.t_crit`, in K.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

- **Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.


  - `Saturation` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `p` | `T` | Saturation pressure in Pa. |
    | `rho_l` | `T` | Saturated liquid molar density in mol/m^3. |
    | `rho_v` | `T` | Saturated vapor molar density in mol/m^3. |
    | `iterations` | `u32` | Number of Newton steps (1 through 100). |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", saturation_t(&fluid, 270.0, 1900.0, 300.0));
  ```

  ```text
  Ok(Saturation { p: 530053.1195513702, rho_l: 2024.0915293837966, rho_v: 374.3464461432054, iterations: 7 })
  ```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:**

  ```rust
  pub fn saturation_p<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      t0: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<SaturationP<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure with `0 < p < fluid.p_crit`, in Pa.
  - `t0` (`T`, unit K): start temperature. Limits: finite start temperature with `0 < t0 < fluid.t_crit`, in K.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

- **Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.


  - `SaturationP` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `t` | `T` | Saturation temperature in K. |
    | `rho_l` | `T` | Saturated liquid density in mol/m^3. |
    | `rho_v` | `T` | Saturated vapor density in mol/m^3. |
    | `iterations` | `u32` | Number of Newton steps, from 1 to 100. |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", saturation_p(&fluid, 249_420.0, 240.0, 2500.0, 150.0));
  ```

  ```text
  Ok(SaturationP { t: 232.6536465989343, rho_l: 2870.1190082050985, rho_v: 160.9677667047617, iterations: 6 })
  ```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:**

  ```rust
  pub fn vaporization<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<Vaporization<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t < fluid.t_crit`, in K.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

- **Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.


  - `Vaporization` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `sat` | `Saturation<T>` | Saturation state used for the properties. |
    | `dh` | `T` | Enthalpy of vaporization, in J/mol. |
    | `ds` | `T` | Entropy of vaporization, in J/(mol K). |
    | `dp_dt` | `T` | Clapeyron slope, in Pa/K. |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", vaporization(&fluid, 270.0, 1900.0, 300.0));
  ```

  ```text
  Ok(Vaporization { sat: Saturation { p: 530053.1195513702, rho_l: 2024.0915293837966, rho_v: 374.3464461432054, iterations: 7 }, dh: 5268.86478163817, ds: 19.514314006067295, dp_dt: 8962.729887980828 })
  ```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:**

  ```rust
  pub fn saturation_slopes<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      liquid0: T,
      vapor0: T,
  ) -> Result<SaturationSlopes<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t < fluid.t_crit`, in K.
  - `liquid0` (`T`, unit mol/m³): starts. Limits: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.
  - `vapor0` (`T`, unit mol/m³): starts. Limits: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

- **Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).


  - `SaturationSlopes` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `vap` | `Vaporization<T>` | Vaporization properties at the saturation state. |
    | `drho_l_dt` | `T` | Slope of the saturated liquid density. |
    | `drho_v_dt` | `T` | Slope of the saturated vapor density. |
    | `dh_l_dt` | `T` | Slope of the saturated liquid enthalpy. |
    | `dh_v_dt` | `T` | Slope of the saturated vapor enthalpy. |
    | `c_sat_l` | `T` | Saturated heat capacity of the liquid, `t ds/dT` along the line. |
    | `c_sat_v` | `T` | Saturated heat capacity of the vapor, `t ds/dT` along the line. |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", saturation_slopes(&fluid, 270.0, 1900.0, 300.0));
  ```

  ```text
  Ok(SaturationSlopes { vap: Vaporization { sat: Saturation { p: 530053.1195513702, rho_l: 2024.0915293837966, rho_v: 374.3464461432054, iterations: 7 }, dh: 5268.86478163817, ds: 19.514314006067295, dp_dt: 8962.729887980828 }, drho_l_dt: -22.94240924221149, drho_v_dt: 8.244706157370597, dh_l_dt: 85.4042170275207, dh_v_dt: -7.021706589176148, c_sat_l: 80.97619104259434, c_sat_v: -30.964046580169825 })
  ```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:**

  ```rust
  pub fn flash_ph<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      h: T,
      t_lo: T,
      t_hi: T,
  ) -> Result<PxFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure > 0 Pa.
  - `h` (`T`, unit J/mol): molar enthalpy in J/mol, either sign. Limits: finite molar enthalpy in J/mol, either sign.
  - `t_lo` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`.
  - `t_hi` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`.

- **Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.


  - `PxFlash` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `t` | `T` | Temperature in K. |
    | `rho` | `T` | Bulk molar density, including the mixture specific volume. |
    | `quality` | `Option<T>` | Vapor mole fraction on coexistence, including the endpoints. |
- **Errors:**
  - Cause: An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", flash_ph(&fluid, 200_000.0, 5_000.0, 150.0, 600.0));
  ```

  ```text
  Ok(PxFlash { t: 223.9384942121127, rho: 142.65087238696873, quality: Some(0.9001107281305719) })
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:**

  ```rust
  pub fn flash_ps<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      s: T,
      t_lo: T,
      t_hi: T,
  ) -> Result<PxFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure > 0 Pa.
  - `s` (`T`, unit J/(mol K)): molar entropy in J/(mol K), either sign. Limits: finite molar entropy in J/(mol K), either sign.
  - `t_lo` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`.
  - `t_hi` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`.

- **Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

- **Errors:**
  - Cause: An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", flash_ps(&fluid, 200_000.0, 20.0, 150.0, 600.0));
  ```

  ```text
  Ok(PxFlash { t: 223.9384942121127, rho: 180.20855675084098, quality: Some(0.7034013310567065) })
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:**

  ```rust
  pub fn flash_tq<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      quality: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<QualityFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t < fluid.t_crit`, in K.
  - `quality` (`T`, no unit): vapor mole fraction. Limits: finite vapor mole fraction from 0 to 1, without units.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

- **Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).


  - `QualityFlash` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `t` | `T` | Saturation temperature in K. |
    | `p` | `T` | Saturation pressure in Pa. |
    | `rho_l` | `T` | Saturated liquid density in mol/m³. |
    | `rho_v` | `T` | Saturated vapor density in mol/m³. |
    | `rho` | `T` | Mixture density in mol/m³. |
    | `u` | `T` | Mixture internal energy in J/mol. |
    | `h` | `T` | Mixture enthalpy in J/mol. |
    | `s` | `T` | Mixture entropy in J/(mol K). |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", flash_tq(&fluid, 270.0, 0.5, 1900.0, 300.0));
  ```

  ```text
  Ok(QualityFlash { t: 270.0, p: 530053.1195513702, rho_l: 2024.0915293837966, rho_v: 374.3464461432054, rho: 631.8374528963167, u: 2620.858000720276, h: 3459.7654081897585, s: 16.81286069335797 })
  ```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:**

  ```rust
  pub fn flash_pq<T: Float>(
      fluid: &Fluid<'_, T>,
      p: T,
      quality: T,
      t0: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<QualityFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `p` (`T`, unit Pa): pressure. Limits: finite pressure with `0 < p < fluid.p_crit`, in Pa.
  - `t0` (`T`, unit K): start temperature. Limits: finite start temperature with `0 < t0 < fluid.t_crit`, in K.
  - `quality` (`T`, no unit): vapor mole fraction. Limits: finite vapor mole fraction from 0 to 1, without units.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

- **Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      flash_pq(&fluid, 249_420.0, 0.5, 240.0, 2500.0, 150.0),
  );
  ```

  ```text
  Ok(QualityFlash { t: 232.6536465989343, p: 249420.0, rho_l: 2870.1190082050985, rho_v: 160.9677667047617, rho: 304.8389447322235, u: 1055.6377275687632, h: 1873.8402712729326, s: 12.985597428345315 })
  ```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:**

  ```rust
  pub fn flash_trho<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
      rho: T,
      rho_l0: T,
      vapor_start: T,
  ) -> Result<DensityFlash<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.
  - `rho` (`T`, unit mol/m³): bulk molar density. Limits: finite bulk molar density > 0 mol/m³.
  - `rho_l0` (`T`, unit mol/m³): liquid start density. Limits: finite liquid start density > 0 mol/m³.
  - `vapor_start` (`T`, unit mol/m³): vapor start density. Limits: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

- **Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.


  - `DensityFlash` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `quality` | `T` | Vapor mole fraction, strictly between zero and one. |
    | `flash` | `QualityFlash<T>` | Saturation endpoints and mixture properties. |
- **Errors:**
  - Cause: A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", flash_trho(&fluid, 270.0, 1000.0, 1900.0, 300.0));
  ```

  ```text
  Ok(TwoPhase { quality: 0.23237834041435124, flash: QualityFlash { t: 270.0, p: 530053.1195513702, rho_l: 2024.0915293837966, rho_v: 374.34644614320536, rho: 999.9999999999998, u: 1519.6499516440044, h: 2049.703071195375, s: 11.590407593378771 } })
  ```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:**

  ```rust
  pub fn ancillary_pressure<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      p_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `p_crit` (`T`, unit Pa): critical pressure. Limits: finite critical pressure > 0 Pa.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.


  - `AncillaryTerm` fields:

    | Field | Type | Meaning |
    |---|---|---|
    | `n` | `T` | The coefficient `n` (finite). |
    | `t` | `T` | The exponent `t` (finite, greater than 0). |
- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", ancillary_pressure(&p_terms, 300.0, 831_400.0, 270.0));
  ```

  ```text
  Ok(530124.0452583423)
  ```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:**

  ```rust
  pub fn ancillary_liquid_density<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      rho_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `rho_crit` (`T`, unit mol/m³): critical density. Limits: finite critical density > 0 mol/m³.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_liquid_density(&l_terms, 300.0, 1000.0, 270.0),
  );
  ```

  ```text
  Ok(2024.577961894555)
  ```

- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:**

  ```rust
  pub fn ancillary_vapor_density<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      rho_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `rho_crit` (`T`, unit mol/m³): critical density. Limits: finite critical density > 0 mol/m³.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_vapor_density(&v_terms, 300.0, 1000.0, 270.0),
  );
  ```

  ```text
  Ok(374.01164252267006)
  ```

- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:**

  ```rust
  pub fn ancillary_pressure_dt<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      p_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `p_crit` (`T`, unit Pa): critical value. Limits: finite critical value > 0 Pa.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Temperature slope in Pa/K.

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_pressure_dt(&p_terms, 300.0, 831_400.0, 270.0),
  );
  ```

  ```text
  Ok(8835.400754305705)
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:**

  ```rust
  pub fn ancillary_liquid_density_dt<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      rho_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `rho_crit` (`T`, unit mol/m³): critical value. Limits: finite critical value > 0 mol/m³.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Temperature slope in mol/(m³ K).

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_liquid_density_dt(&l_terms, 300.0, 1000.0, 270.0),
  );
  ```

  ```text
  Ok(-17.07629936490925)
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:**

  ```rust
  pub fn ancillary_vapor_density_dt<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      rho_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `rho_crit` (`T`, unit mol/m³): critical value. Limits: finite critical value > 0 mol/m³.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Temperature slope in mol/(m³ K).

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_vapor_density_dt(&v_terms, 300.0, 1000.0, 270.0),
  );
  ```

  ```text
  Ok(6.130476896956865)
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:**

  ```rust
  pub fn surface_tension<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules. Limits: Here `n` is in N/m.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Surface tension in N/m; zero at the critical temperature.

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", surface_tension(&s_terms, 300.0, 270.0));
  ```

  ```text
  Ok(0.003154786722400967)
  ```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:**

  ```rust
  pub fn surface_tension_dt<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules. Limits: Here `n` is in N/m.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `t` (`T`, unit K): temperature. Limits: finite temperature with `0 < t <= t_crit`, in K.

- **Result:** Surface-tension slope in N/(m K).

- **Errors:**
  - Cause: A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", surface_tension_dt(&s_terms, 300.0, 270.0));
  ```

  ```text
  Ok(-0.00012619146889603864)
  ```

- **Method:** Differentiates the power sum with respect to temperature.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:**

  ```rust
  pub fn ancillary_temperature<T: Float>(
      terms: &[AncillaryTerm<T>],
      t_crit: T,
      p_crit: T,
      t_min: T,
      p: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `terms` (`&[AncillaryTerm<T>]`, no unit): ancillary terms under the shared rules.
  - `t_crit` (`T`, unit K): critical temperature. Limits: finite critical temperature > 0 K.
  - `p_crit` (`T`, unit Pa): critical pressure. Limits: finite critical pressure > 0 Pa.
  - `t_min` (`T`, unit K): lower bracket temperature. Limits: finite lower bracket temperature with `0 < t_min < t_crit`, in K.
  - `p` (`T`, unit Pa): target pressure. Limits: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

- **Result:** Estimated temperature in K within `[t_min, t_crit]`.

- **Errors:**
  - Cause: An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      ancillary_temperature(
          &p_terms,
          300.0,
          831_400.0,
          200.0,
          500_000.0,
      ),
  );
  ```

  ```text
  Ok(266.53487319957253)
  ```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:**

  ```rust
  pub fn saturation_p_from_ancillary<T: Float>(
      fluid: &Fluid<'_, T>,
      pressure: &[AncillaryTerm<T>],
      liquid: &[AncillaryTerm<T>],
      vapor: &[AncillaryTerm<T>],
      t_min: T,
      p: T,
  ) -> Result<SaturationP<T>, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `pressure` (`&[AncillaryTerm<T>]`, no unit): ancillary term lists for pressure, liquid density and vapor density under the shared rules.
  - `liquid` (`&[AncillaryTerm<T>]`, no unit): ancillary term lists for pressure, liquid density and vapor density under the shared rules.
  - `vapor` (`&[AncillaryTerm<T>]`, no unit): ancillary term lists for pressure, liquid density and vapor density under the shared rules.
  - `t_min` (`T`, unit K): lower bracket temperature. Limits: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K.
  - `p` (`T`, unit Pa): target pressure. Limits: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

- **Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

- **Errors:**
  - Cause: Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.
  - `NoConvergence`: Give start values closer to the answer, then call the function again.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      saturation_p_from_ancillary(
          &fluid,
          &p_terms,
          &l_terms,
          &v_terms,
          200.0,
          530_000.0,
      ),
  );
  ```

  ```text
  Ok(SaturationP { t: 269.99407313773645, rho_l: 2024.227504078129, rho_v: 374.2975845439841, iterations: 5 })
  ```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:**

  ```rust
  pub fn virial_b<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** Second virial coefficient in m³/mol; either sign is allowed.

- **Errors:**
  - Cause: A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", virial_b(&fluid, 300.0));
  ```

  ```text
  Ok(-0.001)
  ```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:**

  ```rust
  pub fn virial_c<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

- **Errors:**
  - Cause: A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", virial_c(&fluid, 300.0));
  ```

  ```text
  Ok(3.333333333333333e-7)
  ```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:**

  ```rust
  pub fn virial_b_dt<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

- **Errors:**
  - Cause: A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", virial_b_dt(&fluid, 300.0));
  ```

  ```text
  Ok(3.3333333333333337e-6)
  ```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:**

  ```rust
  pub fn joule_thomson_zero_density<T: Float>(
      fluid: &Fluid<'_, T>,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t` (`T`, unit K): temperature. Limits: finite temperature > 0 K.

- **Result:** Limiting Joule-Thomson coefficient in K/Pa.

- **Errors:**
  - Cause: A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", joule_thomson_zero_density(&fluid, 300.0));
  ```

  ```text
  Ok(6.873088422282552e-5)
  ```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:**

  ```rust
  pub fn boyle_temperature<T: Float>(
      fluid: &Fluid<'_, T>,
      t_lo: T,
      t_hi: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t_lo` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.
  - `t_hi` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

- **Result:** A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:**
  - Cause: A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!("{:?}", boyle_temperature(&virial_fluid, 100.0, 2000.0));
  ```

  ```text
  Ok(600.0)
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:**

  ```rust
  pub fn joule_thomson_inversion_zero_density<T: Float>(
      fluid: &Fluid<'_, T>,
      t_lo: T,
      t_hi: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fluid` (`&Fluid<'_, T>`, no unit): a model under the shared fluid rules.
  - `t_lo` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.
  - `t_hi` (`T`, unit K): bracket temperatures. Limits: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

- **Result:** A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:**
  - Cause: A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).
  - `InvalidInput`: Correct the input or coefficient that the error message names, so that it follows the limits above.
  - `NoValue`: Move the input to a point where the model gives a finite, stable value, or check the fluid coefficients.

- **Example:** the fluid and the terms come from the setup block in the section Functions.

  ```rust
  println!(
      "{:?}",
      joule_thomson_inversion_zero_density(&virial_fluid, 100.0, 2000.0),
  );
  ```

  ```text
  Ok(1200.0)
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

Not in this language: Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure
Not in this language: Measured::new, Measured::exact, Measured::value, Measured::std_dev, check_correlation, propagate
Not in this language: ancillary_pressure_u, ancillary_pressure_u_f32, ancillary_pressure_propagate, ancillary_pressure_dt_u, ancillary_pressure_dt_u_f32, ancillary_pressure_dt_propagate, ancillary_liquid_density_u, ancillary_liquid_density_u_f32, ancillary_liquid_density_propagate, ancillary_liquid_density_dt_u, ancillary_liquid_density_dt_u_f32, ancillary_liquid_density_dt_propagate, ancillary_vapor_density_u, ancillary_vapor_density_u_f32, ancillary_vapor_density_propagate, ancillary_vapor_density_dt_u, ancillary_vapor_density_dt_u_f32, ancillary_vapor_density_dt_propagate, surface_tension_u, surface_tension_u_f32, surface_tension_propagate, surface_tension_dt_u, surface_tension_dt_u_f32, surface_tension_dt_propagate, melting_pressure_u, melting_pressure_u_f32, melting_pressure_propagate, sublimation_pressure_u, sublimation_pressure_u_f32, sublimation_pressure_propagate, water_viscosity_u, water_viscosity_u_f32, water_viscosity_propagate, water_viscosity_enhanced_u, water_viscosity_enhanced_u_f32, water_viscosity_enhanced_propagate, water_conductivity_u, water_conductivity_u_f32, water_conductivity_propagate, water_conductivity_enhanced_u, water_conductivity_enhanced_u_f32, water_conductivity_enhanced_propagate, WaterConductivityCriticalU::new_u

The batch functions are in the Rust library only.

## Ordinary-water transport (Rust)

- [`water_viscosity`](#water_viscosity)
- [`water_conductivity`](#water_conductivity)
- [`water_viscosity_enhanced`](#water_viscosity_enhanced)
- [`water_conductivity_enhanced`](#water_conductivity_enhanced)

Supply temperature in K and **mass density in kg/m³** (the EOS API uses mol/m³).
The plain calls omit critical enhancement:

```rust
use ricemath_helmholtz::{water_viscosity, water_conductivity};
let mu = water_viscosity(298.15_f64, 998.0)?; // Pa s
let lambda = water_conductivity(298.15_f64, 998.0)?; // W/(m K)
Ok::<(), ricemath_helmholtz::Error>(())
```

For enhancement, call `water_viscosity_enhanced` with density-pressure derivatives at the state
and at 970.644 K at the same density. Call `water_conductivity_enhanced` with
`WaterConductivityCritical` (mass-specific cp and cv, enhanced viscosity and those derivatives).
See the module docs for units, physical ranges, errors and examples. These implement the
International Association for the Properties of Water and Steam releases R12-08 and R15-11;
no water EOS or pressure/phase validation is included.

### `water_viscosity`

- **Call:** `water_viscosity` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** InvalidInput for invalid arguments; NoValue for a nonfinite or nonpositive result.

- **In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Languages:** Rust.

- **Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

- **Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

- **Method:** IAPWS R12-08 base correlation.

### `water_conductivity`

- **Call:** `water_conductivity` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** InvalidInput for invalid arguments; NoValue for a nonfinite or nonpositive result.

- **In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Languages:** Rust.

- **Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

- **Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

- **Method:** IAPWS R15-11 base correlation.

### `water_viscosity_enhanced`

- **Call:** `water_viscosity_enhanced` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** InvalidInput for invalid arguments; NoValue for a nonfinite or nonpositive result.

- **In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Languages:** Rust.

- **Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

- **Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

- **Method:** IAPWS R12-08 scientific critical enhancement.

### `water_conductivity_enhanced`

- **Call:** `water_conductivity_enhanced` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** InvalidInput for invalid arguments; NoValue for a nonfinite or nonpositive result.

- **In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Languages:** Rust.

- **Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

- **Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

- **Method:** IAPWS R15-11 scientific critical enhancement.

## Ice melting and sublimation (Rust)

- [`melting_pressure`](#melting_pressure)
- [`melting_range`](#melting_range)
- [`sublimation_pressure`](#sublimation_pressure)

### `melting_pressure`

- **Call:** `melting_pressure` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

- **In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Languages:** Rust.

- **Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

- **Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

- **Method:** IAPWS R14-08(2011) melting-pressure equations.

### `melting_range`

- **Call:** `melting_range` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** It does not fail.

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Languages:** Rust.

- **Inputs:** ice, one of Ih, III, V, VI, VII.

- **Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

- **Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### `sublimation_pressure`

- **Call:** `sublimation_pressure` (full signature and units in the module docs).

- **Example:** See the executable example in this function's Rust API documentation.

- **Errors:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

- **In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Languages:** Rust.

- **Inputs:** t in K, finite, from 50 K to 273.16 K.

- **Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

- **Method:** IAPWS R14-08(2011) Eq. 6.

### `density_pt_u`


- **In plain words:** Finds `density_pt` with its standard deviation in mol/m³ from independent measured inputs.

- **Call:** `density::density_pt_u`; see the [function guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#density_pt_u).

- **Inputs:** Number-core measured inputs; fixed model coefficients and solver settings.

- **Result:** Value in mol/m³, its standard deviation and an optional warning.

- **Errors:** `Unavailable` for a failed plain call or an unresolved finite slope.

- **Example:** The Rust API documentation includes an executable example.

- **Method:** Independent first-order propagation; f64 precision.


### `virial_b_u`


- **In plain words:** Finds `virial_b` with its standard deviation in m³/mol from independent measured inputs.

- **Call:** `virial::virial_b_u`; see the [function guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#virial_b_u).

- **Inputs:** Number-core measured inputs; fixed model coefficients and solver settings.

- **Result:** Value in m³/mol, its standard deviation and an optional warning.

- **Errors:** `Unavailable` for a failed plain call or an unresolved finite slope.

- **Example:** The Rust API documentation includes an executable example.

- **Method:** Independent first-order propagation; f64 precision.


### `virial_c_u`


- **In plain words:** Finds `virial_c` with its standard deviation in m⁶/mol² from independent measured inputs.

- **Call:** `virial::virial_c_u`; see the [function guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#virial_c_u).

- **Inputs:** Number-core measured inputs; fixed model coefficients and solver settings.

- **Result:** Value in m⁶/mol², its standard deviation and an optional warning.

- **Errors:** `Unavailable` for a failed plain call or an unresolved finite slope.

- **Example:** The Rust API documentation includes an executable example.

- **Method:** Independent first-order propagation; f64 precision.


### `joule_thomson_zero_density_u`


- **In plain words:** Finds `joule_thomson_zero_density` with its standard deviation in K/Pa from independent measured inputs.

- **Call:** `virial::joule_thomson_zero_density_u`; see the [function guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#joule_thomson_zero_density_u).

- **Inputs:** Number-core measured inputs; fixed model coefficients and solver settings.

- **Result:** Value in K/Pa, its standard deviation and an optional warning.

- **Errors:** `Unavailable` for a failed plain call or an unresolved finite slope.

- **Example:** The Rust API documentation includes an executable example.

- **Method:** Independent first-order propagation; f64 precision.


### `ancillary_temperature_u`


- **In plain words:** Finds `ancillary_temperature` with its standard deviation in K from independent measured inputs.

- **Call:** `saturation_p::ancillary_temperature_u`; see the [function guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#ancillary_temperature_u).

- **Inputs:** Number-core measured inputs; fixed model coefficients and solver settings.

- **Result:** Value in K, its standard deviation and an optional warning.

- **Errors:** `Unavailable` for a failed plain call or an unresolved finite slope.

- **Example:** The Rust API documentation includes an executable example.

- **Method:** Independent first-order propagation; f64 precision.


## Errors

The non-exhaustive [Error](https://github.com/ricemath/ricemath-helmholtz/blob/main/src/error.rs) enum has these variants:

- `InvalidInput { name, reason }`: an input is not finite or is outside its domain. The check reports the first bad argument or coefficient field.
- `NoValue { reason }`: an output is not finite. `state` also rejects mechanical instability, and a pressure or squared sound speed that is not positive. Residual evaluation rejects non-analytic Delta = 0. `density_pt` rejects branch roots that are not available. `boyle_temperature` rejects a bracket without a sign change or a zero endpoint. Callers, such as flash and saturation, pass these errors on.
- `NoConvergence { reason }`: the saturation iteration fails its stop rule, leaves its permitted region or finds a rejected trivial solution. When the iterations of both density branches fail, the result is `NoValue`.

Input rules:

- `Fluid::check` requires finite positive constants and `rho_max > rho_crit`. Then it checks the ideal and residual coefficients.
- `Ideal::check` and `Residual::check` apply the term rules in [src/fluid.rs](https://github.com/ricemath/ricemath-helmholtz/blob/main/src/fluid.rs).
- `alpha0` needs delta > 0 and tau > 0. The residual functions accept delta = 0 and need tau > 0.
- State, density, flash and virial inputs need a positive finite temperature, density or pressure.
- Saturation at T needs 0 < T < Tc. Saturation at p needs 0 < p < pc and 0 < initial T < Tc.
- Both saturation functions need positive initial densities, with liquid > vapor.
- Ancillary equations need 0 < T <= Tc and positive term exponents.
- The Boyle temperature needs 0 < lower T < upper T.
- The density solvers keep roots in (0, rho_max].
- The mathematical checks do not prove that an equation of state is valid for a real fluid. You must make sure of this.

## Number types

For an `f64` function `name`, the plain form takes `f64`; `name_f32` takes `f32` and rounds its result once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. Functions generic over `Float` accept `f32` directly through `name`. A ratio result is exact only when the list marks its formula `exact`; otherwise each ratio is rounded once to `f64` before the plain calculation. A 64-bit integer that `f64` cannot hold exactly is an error, not a rounded input. The full list is in [docs/number-forms.tsv](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/number-forms.tsv).

For example, with `terms = [AncillaryTerm { n: 1.0, t: 1.0 }]`, `ancillary_liquid_density(&terms, 250.0, 800.0, 125.0)` returns `Ok(1200.0)`; passing `125.0_f32` to the same generic call returns `Ok(1200.0_f32)`. With exact measurements, `ancillary_liquid_density_u` returns a value of `1200.0` and standard deviation `0.0`. The `_ratio` form with `250`, `800`, and `125` also returns `Ok(1200.0)`.

The library borrows coefficient slices and allocates nothing. Transcendental operations use `libm`.

## Numbers with an uncertainty

Release 0.2.0 Rust API: `uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` re-exports the types shared by the ricemath libraries through `ricemath-core` (`num_core`), so shared inputs need no conversion.
`Measured::new` returns `num_core::measured::UncertainError`; `?` converts it to Helmholtz's unchanged error for `_u` and `_propagate` calls. `Propagated` and `Budget` stay local.
`Fraction` is exported at the root and in `uncertain`; `Measured::from_fraction` rounds once with zero measurement uncertainty.

You do not need this section to use the library. Use it when you measured an input and want the standard deviation of the result. The plain call stays as it is.

| Plain call | Uncertain call |
|---|---|
| `water_viscosity(400.0, 900.0)?` | `water_viscosity_u(t, rho)?` |
| a number in Pa s | `value` (same bits), `std_dev`, optional `warning` |

Make `t` and `rho` with `Measured::new(value, std_dev)?`, in the order of the plain function. A warning `near_limit` names an input that is within 2 standard deviations of its limit. The [guide](docs/guide/numbers-with-an-uncertainty.md) has a worked example, the warnings, correlated inputs and the outputs that are unavailable.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/validation-report.json) covers 53 functions.
For each function and number type, it gives the number of rows, the expected errors, the X comparisons and the largest error.
The report compares this crate with independent calculations.

- Check O replays a 60-digit mpmath calculation. Check S tests that calculation again at 110 digits. The rows include expected errors.
- Check X uses numpy and scipy `float64` textbook forms of the same mathematics. `flash_pt` has no direct X rows, but the tests check its component functions.
- Check P tests identities, limits and monotonicity. The report does not count these property tests.
- The allowed error is `k * eps * scale`, where the scale includes term magnitudes or the noise of the solver. The worst errors are not relative errors or ULPs.
- All measurements use made-up coefficients. They show no accuracy for a real fluid.

## Sources

The crate was written new from formulas in the specifications. No code of another equation-of-state library was copied or ported.
The method names describe the implemented forms. They do not state verified conformance to a publication or a standard.

- Ideal-gas terms and state relations: Span (2000), *Multiparameter Equations of State*.
- Residual term forms: Span and Wagner (2003), and Wagner and Pruss (2002) for the non-analytic term. The crate includes no IAPWS-95 fluid data.
- Saturation at a given temperature: Akasaka (2008).
- Newton iteration, least-Gibbs-energy flash, virial expansion and ancillary forms: textbook methods.
- Reference values for tests: mpmath, numpy and scipy.

[PROVENANCE.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/PROVENANCE.md) gives the details: for each source, whether anyone read it, and the licences. [NOTICE](https://github.com/ricemath/ricemath-helmholtz/blob/main/NOTICE) records third-party material.

## Release notes

### 0.1.2 (crates.io, 2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (crates.io, 2026-12-08)

- You can install `ricemath-helmholtz` from crates.io.

### 0.1.0 (crates.io, 2026-12-08)

- Calculate pressure, energy, entropy, heat capacities and sound speed from temperature and density.
- Find liquid or vapor density from pressure and temperature. Get the stable state and its phase with `flash_pt`.
- Find the pressure at which a liquid boils at a given temperature. Find the boiling temperature at a given pressure. Supply starting liquid and vapor densities for these calculations.
- Estimate boiling pressure and liquid and vapor densities from your own fitted data.
- Calculate low-density gas corrections and find the Boyle temperature, where the first correction is zero.
- Evaluate the ideal-gas and residual energy parts and their first and second rates of change.
- Use `f32` or `f64` numbers. The library uses no memory allocation and can run without the Rust standard library.
- Supply your own fluid model. The package includes no data for real fluids.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).
Licence: MIT OR Apache-2.0.

The [bibliography](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
