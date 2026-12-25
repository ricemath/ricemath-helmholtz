# ricemath-helmholtz, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

## Install

The MATLAB and Octave binding is in this repository only. It is in no package registry and has no File Exchange upload. Build it from a checkout. It needs Rust (`cargo`) and a C compiler. Octave users need `mkoctfile`. MATLAB users need `mex` with a C compiler. The gate tests Octave only. The library version is 0.1.2.

For Octave, from the repository root:

```sh
cargo build --release -p ricemath-helmholtz-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_helmholtz_mex.mex
```

For MATLAB, build the C library as above, then run in MATLAB:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_helmholtz_capi.a
```

Import line: put the folders on the path. MATLAB uses the same line, with the folder of its MEX file in place of `target/matlab`.

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package instead, build the tarball and install it:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_helmholtz_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-helmholtz-0.1.2.tar.gz
pkg load ricemath-helmholtz
```

`build_pkg(out_dir, mex_file)` writes only below `out_dir`. After the import, call each function with the package name `ricemath.helmholtz`, for example `ricemath.helmholtz.version()`.

### What differs between MATLAB and Octave

- **Build:** Octave uses `mkoctfile --mex`. MATLAB uses `mex`.
- **Package:** only Octave has the `pkg install` route above. MATLAB uses the path.
- **Tests:** the gate runs the tests in Octave. The build host has no MATLAB licence, so the gate does not run MATLAB.
- **Calls, errors and results:** the same in both. The error identifiers and the `err` struct do not differ.

## Quick start

The program below gets four results. Then it shows an error: it asks for a power-term sum with a negative `delta`. It uses the second output `err`, so MATLAB throws no error.

```matlab
% EXAMPLE Typical calls of the ricemath.helmholtz functions, with one error.
%   The folders matlab/src, matlab/generated and the MEX file must be on the path.
% Copyright (c) 2026 Kevin J. Rice

anc = [-7.8, 1; 1.2, 1.5];
pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1];
fprintf('version %s\n', ricemath.helmholtz.version());
fprintf('ancillary_pressure %.12g\n', ricemath.helmholtz.ancillary_pressure(anc, 300, 4e6, 280));
fprintf('ancillary_liquid_density %.12g\n', ...
        ricemath.helmholtz.ancillary_liquid_density(anc, 300, 1e4, 280));
fprintf('surface_tension %.12g\n', ricemath.helmholtz.surface_tension(anc, 300, 280));
fprintf('power_terms %.12g %.12g %.12g %.12g %.12g %.12g\n', ...
        ricemath.helmholtz.power_terms(pw, 0.8, 1.2));
[result, err] = ricemath.helmholtz.power_terms([], -1, 1);
fprintf('error: empty %d status %d kind %s\n', isempty(result), err.status, err.kind_name);
fprintf('message: %s\n', err.message);
```

Its printed output:

<!-- expected output of matlab/examples/example.m -->
```text
version 0.1.2
ancillary_pressure 2342650.16434
ancillary_liquid_density 5006.5591118
surface_tension -0.49934408882
power_terms 0.28557042847 0.403542305138 -0.0791349391594 0.574255851743 -0.0406945870112 -0.123826636055
error: empty 1 status 769 kind invalid_input
message: invalid input delta: must be finite and at least 0
```

## Functions

Each function has a double form `name` and a single form `name_f32`. The C export of `name` is `rm_helmholtz_name`. The index links each name to its section.

| Function | Single form | Arguments | Result |
|---|---|---|---|
| [`alpha0`](#alpha0) | `alpha0_f32` | ideal, delta, tau | column |
| [`alphar`](#alphar) | `alphar_f32` | residual, delta, tau | column |
| [`power_terms`](#power_terms) | `power_terms_f32` | terms, delta, tau | column |
| [`gauss_terms`](#gauss_terms) | `gauss_terms_f32` | terms, delta, tau | column |
| [`nonanalytic_terms`](#nonanalytic_terms) | `nonanalytic_terms_f32` | terms, delta, tau | column |
| [`double_exp_terms`](#double_exp_terms) | `double_exp_terms_f32` | terms, delta, tau | column |
| [`sinh_cosh_terms`](#sinh_cosh_terms) | `sinh_cosh_terms_f32` | sinh, cosh, tau | column |
| [`ancillary_pressure`](#ancillary_pressure) | `ancillary_pressure_f32` | terms, t_crit, p_crit, t | scalar |
| [`ancillary_liquid_density`](#ancillary_liquid_density) | `ancillary_liquid_density_f32` | terms, t_crit, rho_crit, t | scalar |
| [`ancillary_vapor_density`](#ancillary_vapor_density) | `ancillary_vapor_density_f32` | terms, t_crit, rho_crit, t | scalar |
| [`ancillary_pressure_dt`](#ancillary_pressure_dt) | `ancillary_pressure_dt_f32` | terms, t_crit, p_crit, t | scalar |
| [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) | `ancillary_liquid_density_dt_f32` | terms, t_crit, rho_crit, t | scalar |
| [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) | `ancillary_vapor_density_dt_f32` | terms, t_crit, rho_crit, t | scalar |
| [`ancillary_temperature`](#ancillary_temperature) | `ancillary_temperature_f32` | terms, t_crit, p_crit, t_min, p | scalar |
| [`surface_tension`](#surface_tension) | `surface_tension_f32` | terms, t_crit, t | scalar |
| [`surface_tension_dt`](#surface_tension_dt) | `surface_tension_dt_f32` | terms, t_crit, t | scalar |
| [`state`](#state) | `state_f32` | fluid, t, rho | column |
| [`state_derived`](#state_derived) | `state_derived_f32` | fluid, t, rho | column |
| [`density_pt`](#density_pt) | `density_pt_f32` | fluid, p, t, phase | scalar |
| [`flash_pt`](#flash_pt) | `flash_pt_f32` | fluid, p, t | column |
| [`flash_ph`](#flash_ph) | `flash_ph_f32` | fluid, p, h, t_lo, t_hi | column |
| [`flash_ps`](#flash_ps) | `flash_ps_f32` | fluid, p, s, t_lo, t_hi | column |
| [`flash_pq`](#flash_pq) | `flash_pq_f32` | fluid, p, quality, t0, rho_l0, vapor_start | column |
| [`flash_tq`](#flash_tq) | `flash_tq_f32` | fluid, t, quality, rho_l0, vapor_start | column |
| [`flash_trho`](#flash_trho) | `flash_trho_f32` | fluid, t, rho, rho_l0, vapor_start | column |
| [`saturation_p`](#saturation_p) | `saturation_p_f32` | fluid, p, t0, rho_l0, vapor_start | column |
| [`saturation_t`](#saturation_t) | `saturation_t_f32` | fluid, t, rho_l0, vapor_start | column |
| [`saturation_p_from_ancillary`](#saturation_p_from_ancillary) | `saturation_p_from_ancillary_f32` | fluid, pressure, liquid, vapor, t_min, p | column |
| [`reducing_gerg`](#reducing_gerg) | `reducing_gerg_f32` | x, pure, pairs | struct |
| [`reducing_lj`](#reducing_lj) | `reducing_lj_f32` | x, pure, pairs | struct |
| [`mixture_alpha`](#mixture_alpha) | `mixture_alpha_f32` | x, components, reducing, delta, tau | struct |
| [`departure`](#departure) | `departure_f32` | x, pairs, delta, tau | struct |
| [`mixture_alpha_departure`](#mixture_alpha_departure) | `mixture_alpha_departure_f32` | x, components, reducing, delta, tau, pairs | struct |
| [`critical_point`](#critical_point) | `critical_point_f32` | fluid, t0, rho0 | column |
| [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) | `saturation_t_from_ancillary_f32` | fluid, liquid, vapor, t | column |
| [`saturation_t_from_spinodal`](#saturation_t_from_spinodal) | `saturation_t_from_spinodal_f32` | fluid, t | column |
| [`saturation_slopes`](#saturation_slopes) | `saturation_slopes_f32` | fluid, t, liquid0, vapor0 | column |
| [`vaporization`](#vaporization) | `vaporization_f32` | fluid, t, rho_l0, rho_v0 | column |
| [`spinodal_densities`](#spinodal_densities) | `spinodal_densities_f32` | fluid, t | column |
| [`boyle_temperature`](#boyle_temperature) | `boyle_temperature_f32` | fluid, t_lo, t_hi | scalar |
| [`joule_thomson_zero_density`](#joule_thomson_zero_density) | `joule_thomson_zero_density_f32` | fluid, t | scalar |
| [`joule_thomson_inversion_zero_density`](#joule_thomson_inversion_zero_density) | `joule_thomson_inversion_zero_density_f32` | fluid, t_lo, t_hi | scalar |
| [`virial_b`](#virial_b) | `virial_b_f32` | fluid, t | scalar |
| [`virial_b_dt`](#virial_b_dt) | `virial_b_dt_f32` | fluid, t | scalar |
| [`virial_c`](#virial_c) | `virial_c_f32` | fluid, t | scalar |
| `version` | none | none | character row with the library version |
| `error_kind` | none | `code` | `int32` array of the low-byte kinds, with the input shape |
| `error_kind_name` | none | `code` | character row for a scalar; cell array with the input shape otherwise |

Words and rules that all functions share:

- **Fluid:** a liquid or a gas made of one substance here.
- **Model:** numbers and rules that describe a substance.
- **Coefficient:** a number that sets part of a model.
- **Term:** one contribution to a sum in a model.
- **Equation of state:** a model that links temperature, pressure and density.
- **Mole (mol):** a unit that counts a fixed large number of molecules.
- **Molar:** measured per mole, rather than per kilogram.
- **Density:** the amount of substance per unit of space, in mol/m³ here.
- **Temperature:** how hot a substance is, in kelvin (K) here.
- **Pressure:** force per unit of area, in pascals (Pa) here.
- **Energy:** the capacity to transfer heat or do work, in joules (J).
- **Enthalpy:** stored energy plus the energy associated with pressure and volume, in J/mol here.
- **Entropy:** a measure of how energy is spread, in J/(mol K) here.
- **Heat capacity:** heat needed for a unit rise in temperature, in J/(mol K) here.
- **Helmholtz energy:** energy available to do work at fixed temperature and volume.
- **Gibbs energy:** energy available to do work at fixed temperature and pressure.
- **Ideal gas:** a model gas with no interactions between molecules.
- **Residual:** the part of a model that adds the effects of molecular interactions.
- **Reduced:** divided by a reference value so that the result has no unit.
- **Derivative or slope:** the rate at which one value changes as an input changes.
- **Partial derivative:** a derivative with other inputs held fixed.
- **Phase:** a form of matter, such as liquid or vapor.
- **Saturation or coexistence:** conditions where liquid and vapor can remain together in balance.
- **Critical point:** the temperature and pressure where the liquid and vapor become indistinguishable.
- **Supercritical:** above both the model's critical temperature and pressure in the phase labels here.
- **Stable:** the available state with the lowest Gibbs energy; mechanical stability alone means pressure rises with density.
- **Flash:** a calculation that finds the state and, where supported, the liquid and vapor amounts.
- **Quality:** the fraction of moles in the vapor phase, from zero for liquid to one for vapor.
- **Ancillary fit:** a short model fitted to data, often used to start a more detailed calculation.
- **Virial coefficient:** a correction to ideal-gas behavior at low density.
- **Boyle temperature:** a temperature where the first low-density correction is zero.
- **Joule-Thomson coefficient:** the temperature response to a pressure change at fixed enthalpy.
- **Compressibility:** how much density changes with pressure.
- **Thermal expansion:** how much volume changes with temperature.
- **Fugacity coefficient:** a measure of departure from ideal-gas behavior used in phase balance.
- **Surface tension:** force per length at a liquid surface, in newtons per metre (N/m).
- **Spinodal:** a density where a uniform state's pressure slope reaches zero.
- **Gaussian:** a bell-shaped contribution to a model.
- **Non-analytic:** a contribution designed for the sharp behavior near a critical point.
- **Planck-Einstein term:** a model contribution that describes molecular energy modes.
- **Hyperbolic sine and cosine:** two mathematical functions used in some ideal-gas models.
- **Logarithm:** the inverse of raising a fixed base to a power; natural logarithms use the base e.
- **Exponential:** the function that raises e to a power.
- **Finite:** neither infinite nor NaN, which means “not a number.”
- **Floating-point number:** a number stored with limited precision; Rust uses `f32` for 32 bits and `f64` for 64 bits.
- **Bracket:** two limits that contain a solution with opposite signs of the error at the limits, or a solution at a limit.
- **Converge:** approach a solution closely enough to meet the solver's stop rule.
- **Newton method:** improve an estimate with the local slope of the error.
- **Bisection:** repeatedly halve a bracket to locate a solution.

All numbers must be finite. A `fluid` is a struct with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. Its constants are finite and greater than 0, and `rho_max` is greater than `rho_crit`. Units are K, mol/m³, J/(mol K), kg/mol and Pa. The full field list is in the [C API page](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md). A term list is a numeric matrix with one row per term and at most 64 rows.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `result = ricemath.helmholtz.alpha0(ideal, delta, tau)` or `[result, err] = ricemath.helmholtz.alpha0(ideal, delta, tau)`. The single-precision call is `ricemath.helmholtz.alpha0_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ideal` | struct | see Limits | the ideal-gas coefficients | coefficients with the shared ideal rules |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density > 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `result = ricemath.helmholtz.alphar(residual, delta, tau)` or `[result, err] = ricemath.helmholtz.alphar(residual, delta, tau)`. The single-precision call is `ricemath.helmholtz.alphar_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `residual` | struct | see Limits | the residual coefficients | see the Method line |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density >= 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `result = ricemath.helmholtz.power_terms(terms, delta, tau)` or `[result, err] = ricemath.helmholtz.power_terms(terms, delta, tau)`. The single-precision call is `ricemath.helmholtz.power_terms_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density >= 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** with `anc = [-7.8, 1; 1.2, 1.5]` and `pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1]`, the call `ricemath.helmholtz.power_terms(pw, 0.8, 1.2)` prints `power_terms 0.28557042847 0.403542305138 -0.0791349391594 0.574255851743 -0.0406945870112 -0.123826636055` (a test runs it).
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `result = ricemath.helmholtz.gauss_terms(terms, delta, tau)` or `[result, err] = ricemath.helmholtz.gauss_terms(terms, delta, tau)`. The single-precision call is `ricemath.helmholtz.gauss_terms_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density >= 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `result = ricemath.helmholtz.nonanalytic_terms(terms, delta, tau)` or `[result, err] = ricemath.helmholtz.nonanalytic_terms(terms, delta, tau)`. The single-precision call is `ricemath.helmholtz.nonanalytic_terms_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density >= 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `result = ricemath.helmholtz.double_exp_terms(terms, delta, tau)` or `[result, err] = ricemath.helmholtz.double_exp_terms(terms, delta, tau)`. The single-precision call is `ricemath.helmholtz.double_exp_terms_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |
| `delta` | double scalar (`single` for `_f32`) | none | reduced density | finite reduced density >= 0, without units |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `result = ricemath.helmholtz.sinh_cosh_terms(sinh, cosh, tau)` or `[result, err] = ricemath.helmholtz.sinh_cosh_terms(sinh, cosh, tau)`. The single-precision call is `ricemath.helmholtz.sinh_cosh_terms_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sinh` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the sinh terms | see the Method line |
| `cosh` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the cosh terms | lists of coefficients without units, each with finite `v` and finite positive `theta` |
| `tau` | double scalar (`single` for `_f32`) | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `result = ricemath.helmholtz.ancillary_pressure(terms, t_crit, p_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_pressure(terms, t_crit, p_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_pressure_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | double scalar (`single` for `_f32`) | Pa | critical pressure | finite critical pressure > 0 Pa |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Pressure in Pa. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** with `anc = [-7.8, 1; 1.2, 1.5]` and `pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1]`, the call `ricemath.helmholtz.ancillary_pressure(anc, 300, 4e6, 280)` prints `ancillary_pressure 2342650.16434` (a test runs it).
- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `result = ricemath.helmholtz.ancillary_liquid_density(terms, t_crit, rho_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_liquid_density(terms, t_crit, rho_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_liquid_density_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | double scalar (`single` for `_f32`) | mol/m³ | critical density | finite critical density > 0 mol/m³ |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** with `anc = [-7.8, 1; 1.2, 1.5]` and `pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1]`, the call `ricemath.helmholtz.ancillary_liquid_density(anc, 300, 1e4, 280)` prints `ancillary_liquid_density 5006.5591118` (a test runs it).
- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `result = ricemath.helmholtz.ancillary_vapor_density(terms, t_crit, rho_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_vapor_density(terms, t_crit, rho_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_vapor_density_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | double scalar (`single` for `_f32`) | mol/m³ | critical density | finite critical density > 0 mol/m³ |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `result = ricemath.helmholtz.ancillary_pressure_dt(terms, t_crit, p_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_pressure_dt(terms, t_crit, p_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_pressure_dt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | double scalar (`single` for `_f32`) | Pa | critical pressure | finite critical value > 0 Pa |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Temperature slope in Pa/K.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `result = ricemath.helmholtz.ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_liquid_density_dt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | double scalar (`single` for `_f32`) | mol/m³ | critical density | finite critical value > 0 mol/m³ |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Temperature slope in mol/(m³ K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `result = ricemath.helmholtz.ancillary_vapor_density_dt(terms, t_crit, rho_crit, t)` or `[result, err] = ricemath.helmholtz.ancillary_vapor_density_dt(terms, t_crit, rho_crit, t)`. The single-precision call is `ricemath.helmholtz.ancillary_vapor_density_dt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | double scalar (`single` for `_f32`) | mol/m³ | critical density | finite critical value > 0 mol/m³ |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Temperature slope in mol/(m³ K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `result = ricemath.helmholtz.ancillary_temperature(terms, t_crit, p_crit, t_min, p)` or `[result, err] = ricemath.helmholtz.ancillary_temperature(terms, t_crit, p_crit, t_min, p)`. The single-precision call is `ricemath.helmholtz.ancillary_temperature_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | double scalar (`single` for `_f32`) | Pa | critical pressure | finite critical pressure > 0 Pa |
| `t_min` | double scalar (`single` for `_f32`) | K | lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |

- **Result:** a numeric scalar. Meaning: Estimated temperature in K within `[t_min, t_crit]`.
- **Errors:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `result = ricemath.helmholtz.surface_tension(terms, t_crit, t)` or `[result, err] = ricemath.helmholtz.surface_tension(terms, t_crit, t)`. The single-precision call is `ricemath.helmholtz.surface_tension_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules; Here `n` is in N/m |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Surface tension in N/m; zero at the critical temperature.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** with `anc = [-7.8, 1; 1.2, 1.5]` and `pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1]`, the call `ricemath.helmholtz.surface_tension(anc, 300, 280)` prints `surface_tension -0.49934408882` (a test runs it).
- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `result = ricemath.helmholtz.surface_tension_dt(terms, t_crit, t)` or `[result, err] = ricemath.helmholtz.surface_tension_dt(terms, t_crit, t)`. The single-precision call is `ricemath.helmholtz.surface_tension_dt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | the list of terms | ancillary terms under the shared rules; Here `n` is in N/m |
| `t_crit` | double scalar (`single` for `_f32`) | K | critical temperature | finite critical temperature > 0 K |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a numeric scalar. Meaning: Surface-tension slope in N/(m K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Differentiates the power sum with respect to temperature.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `result = ricemath.helmholtz.state(fluid, t, rho)` or `[result, err] = ricemath.helmholtz.state(fluid, t, rho)`. The single-precision call is `ricemath.helmholtz.state_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |
| `rho` | double scalar (`single` for `_f32`) | mol/m³ | molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.
- **Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `result = ricemath.helmholtz.state_derived(fluid, t, rho)` or `[result, err] = ricemath.helmholtz.state_derived(fluid, t, rho)`. The single-precision call is `ricemath.helmholtz.state_derived_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |
| `rho` | double scalar (`single` for `_f32`) | mol/m³ | molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.
- **Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Calls `state`, then calculates the six response properties from its values.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `result = ricemath.helmholtz.density_pt(fluid, p, t, phase)` or `[result, err] = ricemath.helmholtz.density_pt(fluid, p, t, phase)`. The single-precision call is `ricemath.helmholtz.density_pt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure > 0 Pa |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units |
| `phase` | double scalar (`single` for `_f32`) | none | phase to find | see the Method line |

- **Result:** a numeric scalar. Meaning: Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.
- **Errors:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `result = ricemath.helmholtz.flash_pt(fluid, p, t)` or `[result, err] = ricemath.helmholtz.flash_pt(fluid, p, t)`. The single-precision call is `ricemath.helmholtz.flash_pt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure > 0 Pa |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.
- **Errors:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `result = ricemath.helmholtz.flash_ph(fluid, p, h, t_lo, t_hi)` or `[result, err] = ricemath.helmholtz.flash_ph(fluid, p, h, t_lo, t_hi)`. The single-precision call is `ricemath.helmholtz.flash_ph_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure > 0 Pa |
| `h` | double scalar (`single` for `_f32`) | J/mol | molar enthalpy | finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_lo` | double scalar (`single` for `_f32`) | K | lower end of the search range | see the Method line |
| `t_hi` | double scalar (`single` for `_f32`) | K | upper end of the search range | see the Method line |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.
- **Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `result = ricemath.helmholtz.flash_ps(fluid, p, s, t_lo, t_hi)` or `[result, err] = ricemath.helmholtz.flash_ps(fluid, p, s, t_lo, t_hi)`. The single-precision call is `ricemath.helmholtz.flash_ps_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure > 0 Pa |
| `s` | double scalar (`single` for `_f32`) | J/(mol K) | molar entropy | finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_lo` | double scalar (`single` for `_f32`) | K | lower end of the search range | see the Method line |
| `t_hi` | double scalar (`single` for `_f32`) | K | upper end of the search range | see the Method line |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.
- **Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `result = ricemath.helmholtz.flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)` or `[result, err] = ricemath.helmholtz.flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)`. The single-precision call is `ricemath.helmholtz.flash_pq_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `quality` | double scalar (`single` for `_f32`) | none | vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `t0` | double scalar (`single` for `_f32`) | K | starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | double scalar (`single` for `_f32`) | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `result = ricemath.helmholtz.flash_tq(fluid, t, quality, rho_l0, vapor_start)` or `[result, err] = ricemath.helmholtz.flash_tq(fluid, t, quality, rho_l0, vapor_start)`. The single-precision call is `ricemath.helmholtz.flash_tq_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `quality` | double scalar (`single` for `_f32`) | none | vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | double scalar (`single` for `_f32`) | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `result = ricemath.helmholtz.flash_trho(fluid, t, rho, rho_l0, vapor_start)` or `[result, err] = ricemath.helmholtz.flash_trho(fluid, t, rho, rho_l0, vapor_start)`. The single-precision call is `ricemath.helmholtz.flash_trho_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |
| `rho` | double scalar (`single` for `_f32`) | mol/m³ | molar density | finite bulk molar density > 0 mol/m³ |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | double scalar (`single` for `_f32`) | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `result = ricemath.helmholtz.saturation_p(fluid, p, t0, rho_l0, vapor_start)` or `[result, err] = ricemath.helmholtz.saturation_p(fluid, p, t0, rho_l0, vapor_start)`. The single-precision call is `ricemath.helmholtz.saturation_p_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `t0` | double scalar (`single` for `_f32`) | K | starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | double scalar (`single` for `_f32`) | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `result = ricemath.helmholtz.saturation_t(fluid, t, rho_l0, vapor_start)` or `[result, err] = ricemath.helmholtz.saturation_t(fluid, t, rho_l0, vapor_start)`. The single-precision call is `ricemath.helmholtz.saturation_t_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | double scalar (`single` for `_f32`) | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `result = ricemath.helmholtz.saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p)` or `[result, err] = ricemath.helmholtz.saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p)`. The single-precision call is `ricemath.helmholtz.saturation_p_from_ancillary_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules |
| `pressure` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | pressure fit terms | see the Method line |
| `liquid` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | liquid density fit terms | see the Method line |
| `vapor` | double matrix, one row per term, at most 64 rows (`single` for `_f32`) | see Limits | vapor density fit terms | see the Method line |
| `t_min` | double scalar (`single` for `_f32`) | K | lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
| `p` | double scalar (`single` for `_f32`) | Pa | pressure | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.
- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `result = ricemath.helmholtz.saturation_slopes(fluid, t, liquid0, vapor0)` or `[result, err] = ricemath.helmholtz.saturation_slopes(fluid, t, liquid0, vapor0)`. The single-precision call is `ricemath.helmholtz.saturation_slopes_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
| `liquid0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | see the Method line |
| `vapor0` | double scalar (`single` for `_f32`) | mol/m³ | starting vapor density | see the Method line |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `result = ricemath.helmholtz.vaporization(fluid, t, rho_l0, rho_v0)` or `[result, err] = ricemath.helmholtz.vaporization(fluid, t, rho_l0, rho_v0)`. The single-precision call is `ricemath.helmholtz.vaporization_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | double scalar (`single` for `_f32`) | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `rho_v0` | double scalar (`single` for `_f32`) | mol/m³ | starting vapor density | see the Method line |

- **Result:** a numeric column vector with the fields in the C order. Meaning: A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `result = ricemath.helmholtz.critical_point(fluid, t0, rho0)` or `[result, err] = ricemath.helmholtz.critical_point(fluid, t0, rho0)`. The single-precision call is `ricemath.helmholtz.critical_point_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Meaning |
|---|---|---|
| `fluid` | struct | a model under the shared fluid rules |
| `t0` | double scalar (`single` for `_f32`) | start temperature in K, finite and > 0 |
| `rho0` | double scalar (`single` for `_f32`) | start density in mol/m³, above 0 and at most `rho_max` |

- **Result:** a numeric column vector with the fields in the C order. Meaning: Critical temperature in K, density in mol/m³, pressure in Pa and the step count.
- **Errors:** An input is invalid (`InvalidInput`), a value is not finite or has no solution range (`NoValue`), or a solve does not converge (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input`, `ricemath:helmholtz:no_value` or `ricemath:helmholtz:no_convergence`.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `result = ricemath.helmholtz.saturation_t_from_ancillary(fluid, liquid, vapor, t)` or `[result, err] = ricemath.helmholtz.saturation_t_from_ancillary(fluid, liquid, vapor, t)`. The single-precision call is `ricemath.helmholtz.saturation_t_from_ancillary_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Meaning |
|---|---|---|
| `fluid` | struct | a model under the shared fluid rules |
| `liquid` | term array | liquid density fit terms |
| `vapor` | term array | vapor density fit terms |
| `t` | double scalar (`single` for `_f32`) | temperature in K below the critical temperature |

- **Result:** a numeric column vector with the fields in the C order. Meaning: Saturation pressure in Pa, both densities in mol/m³ and the step count.
- **Errors:** An input is invalid (`InvalidInput`), a value is not finite or has no solution range (`NoValue`), or a solve does not converge (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input`, `ricemath:helmholtz:no_value` or `ricemath:helmholtz:no_convergence`.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates both density fits, then runs the saturation solve.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `result = ricemath.helmholtz.saturation_t_from_spinodal(fluid, t)` or `[result, err] = ricemath.helmholtz.saturation_t_from_spinodal(fluid, t)`. The single-precision call is `ricemath.helmholtz.saturation_t_from_spinodal_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Meaning |
|---|---|---|
| `fluid` | struct | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | temperature in K, above 0 and below the critical temperature |

- **Result:** a numeric column vector with the fields in the C order. Meaning: Saturation pressure in Pa, both densities in mol/m³ and the step count.
- **Errors:** An input is invalid (`InvalidInput`), a value is not finite or has no solution range (`NoValue`), or a solve does not converge (`NoConvergence`). The thrown identifier is `ricemath:helmholtz:invalid_input`, `ricemath:helmholtz:no_value` or `ricemath:helmholtz:no_convergence`.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Bisects the pressure between the stability limits, then polishes the result.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `result = ricemath.helmholtz.spinodal_densities(fluid, t)` or `[result, err] = ricemath.helmholtz.spinodal_densities(fluid, t)`. The single-precision call is `ricemath.helmholtz.spinodal_densities_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric column vector with the fields in the C order. Meaning: Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `result = ricemath.helmholtz.boyle_temperature(fluid, t_lo, t_hi)` or `[result, err] = ricemath.helmholtz.boyle_temperature(fluid, t_lo, t_hi)`. The single-precision call is `ricemath.helmholtz.boyle_temperature_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_lo` | double scalar (`single` for `_f32`) | K | lower end of the search range | see the Method line |
| `t_hi` | double scalar (`single` for `_f32`) | K | upper end of the search range | see the Method line |

- **Result:** a numeric scalar. Meaning: A root temperature in K within the bracket; the interval can contain more than one root.
- **Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `result = ricemath.helmholtz.joule_thomson_zero_density(fluid, t)` or `[result, err] = ricemath.helmholtz.joule_thomson_zero_density(fluid, t)`. The single-precision call is `ricemath.helmholtz.joule_thomson_zero_density_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric scalar. Meaning: Limiting Joule-Thomson coefficient in K/Pa.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `result = ricemath.helmholtz.joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)` or `[result, err] = ricemath.helmholtz.joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)`. The single-precision call is `ricemath.helmholtz.joule_thomson_inversion_zero_density_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_lo` | double scalar (`single` for `_f32`) | K | lower end of the search range | see the Method line |
| `t_hi` | double scalar (`single` for `_f32`) | K | upper end of the search range | see the Method line |

- **Result:** a numeric scalar. Meaning: A root temperature in K within the bracket; the interval can contain more than one root.
- **Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `result = ricemath.helmholtz.virial_b(fluid, t)` or `[result, err] = ricemath.helmholtz.virial_b(fluid, t)`. The single-precision call is `ricemath.helmholtz.virial_b_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric scalar. Meaning: Second virial coefficient in m³/mol; either sign is allowed.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `result = ricemath.helmholtz.virial_b_dt(fluid, t)` or `[result, err] = ricemath.helmholtz.virial_b_dt(fluid, t)`. The single-precision call is `ricemath.helmholtz.virial_b_dt_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric scalar. Meaning: Temperature derivative of the second virial coefficient in m³/(mol K).
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `result = ricemath.helmholtz.virial_c(fluid, t)` or `[result, err] = ricemath.helmholtz.virial_c(fluid, t)`. The single-precision call is `ricemath.helmholtz.virial_c_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | struct | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | double scalar (`single` for `_f32`) | K | temperature | finite temperature > 0 K |

- **Result:** a numeric scalar. Meaning: Third virial coefficient in m⁶/mol²; either sign is allowed.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. The thrown identifier is `ricemath:helmholtz:invalid_input` for `InvalidInput`, `ricemath:helmholtz:no_value` for `NoValue` and `ricemath:helmholtz:no_convergence` for `NoConvergence`. Correct the input that the message names.
- **Example:** no printed result is shown here, because no program run of this call is checked by the gate. The Quick start shows the call style.
- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `version`

- **In plain words:** Tells you which library version is loaded.
- **Call:** `ricemath.helmholtz.version()`
- **Inputs:** none.
- **Result:** a character row, for example `0.1.2`.
- **Errors:** none.
- **Example:** the Quick start program prints `version 0.1.2`.
- **Method:** Returns the version text of the C library.

### `error_kind`

- **In plain words:** Turns an error code into its kind number.
- **Call:** `ricemath.helmholtz.error_kind(code)`
- **Inputs:** `code`: a numeric array of codes, for example the `status` field of `err`. Any array size.
- **Result:** an `int32` array of the low-byte kinds, with the input shape.
- **Errors:** none.
- **Example:** the status `769` of the Quick start error has the kind `1`, which is `invalid_input`.
- **Method:** Takes the low byte of each code.

### `error_kind_name`

- **In plain words:** Turns an error code into the name of its kind.
- **Call:** `ricemath.helmholtz.error_kind_name(code)`
- **Inputs:** `code`: a numeric array of codes. Any array size.
- **Result:** a character row for a scalar code; a cell array with the input shape otherwise.
- **Errors:** none.
- **Example:** the status `769` gives `invalid_input`, as the Quick start shows.
- **Method:** Looks up the kind name in the C library.

Not in this language: Derivs::plus, Derivs::to_array, Derivs::zero, Float::abs, Float::exp, Float::exp_m1, Float::from_f64, Float::from_u32, Float::is_finite, Float::ln, Float::ln_1p, Float::mul_add, Float::powf, Float::powi, Float::sqrt, Float::to_f64, Fluid::check, Ideal::check, Residual::check, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure

The batch functions are in the Rust library only.

### `reducing_gerg`

- **In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

- **Call:** `result = ricemath.helmholtz.reducing_gerg(x, pure, pairs)` or `[result, err] = ricemath.helmholtz.reducing_gerg(x, pure, pairs)`. The single-precision call is `ricemath.helmholtz.reducing_gerg_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Meaning |
|---|---|
| `x` | double vector, at most 8 mole fractions; its length sets the component count |
| `pure` | double matrix, one row per component: `t_c`, `rho_c` |
| `pairs` | see the C layout in docs/c-api.md: a matrix of pair rows, or a cell array of structs for the departure pairs |

- **Result:** a struct with the fields `dt_dx`, `drho_dx` (columns, one entry per component) and `out` (`t_r`, `rho_r`).
- **Errors:** An input is invalid (`InvalidInput`), or a value has no solution (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` or `ricemath:helmholtz:no_value`.

### `reducing_lj`

- **In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

- **Call:** `result = ricemath.helmholtz.reducing_lj(x, pure, pairs)` or `[result, err] = ricemath.helmholtz.reducing_lj(x, pure, pairs)`. The single-precision call is `ricemath.helmholtz.reducing_lj_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Meaning |
|---|---|
| `x` | double vector, at most 8 mole fractions; its length sets the component count |
| `pure` | double matrix, one row per component: `t_c`, `rho_c` |
| `pairs` | see the C layout in docs/c-api.md: a matrix of pair rows, or a cell array of structs for the departure pairs |

- **Result:** a struct with the fields `dt_dx`, `drho_dx` (columns, one entry per component) and `out` (`t_r`, `rho_r`).
- **Errors:** An input is invalid (`InvalidInput`), or a value has no solution (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` or `ricemath:helmholtz:no_value`.

### `mixture_alpha`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

- **Call:** `result = ricemath.helmholtz.mixture_alpha(x, components, reducing, delta, tau)` or `[result, err] = ricemath.helmholtz.mixture_alpha(x, components, reducing, delta, tau)`. The single-precision call is `ricemath.helmholtz.mixture_alpha_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Meaning |
|---|---|
| `x` | double vector, at most 8 mole fractions; its length sets the component count |
| `components` | cell array with one component struct per component (`critical`, `ideal`, `residual`) |
| `reducing` | struct with `t_r` and `rho_r` |
| `delta` | double scalar (`single` for `_f32`), reduced density |
| `tau` | double scalar (`single` for `_f32`), inverse reduced temperature |

- **Result:** a struct with the fields `ideal_dx`, `residual_dx` (columns) and `out` (12 values: ideal then residual derivatives).
- **Errors:** An input is invalid (`InvalidInput`), or a value has no solution (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` or `ricemath:helmholtz:no_value`.

### `departure`

- **In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

- **Call:** `result = ricemath.helmholtz.departure(x, pairs, delta, tau)` or `[result, err] = ricemath.helmholtz.departure(x, pairs, delta, tau)`. The single-precision call is `ricemath.helmholtz.departure_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Meaning |
|---|---|
| `x` | double vector, at most 8 mole fractions; its length sets the component count |
| `pairs` | see the C layout in docs/c-api.md: a matrix of pair rows, or a cell array of structs for the departure pairs |
| `delta` | double scalar (`single` for `_f32`), reduced density |
| `tau` | double scalar (`single` for `_f32`), inverse reduced temperature |

- **Result:** a struct with the fields `dx` (column) and `out` (6 values: a, a_d, a_t, a_dd, a_dt, a_tt).
- **Errors:** An input is invalid (`InvalidInput`), or a value has no solution (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` or `ricemath:helmholtz:no_value`.

### `mixture_alpha_departure`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

- **Call:** `result = ricemath.helmholtz.mixture_alpha_departure(x, components, reducing, delta, tau, pairs)` or `[result, err] = ricemath.helmholtz.mixture_alpha_departure(x, components, reducing, delta, tau, pairs)`. The single-precision call is `ricemath.helmholtz.mixture_alpha_departure_f32(...)`: it takes and returns `single`.
- **Inputs:**

| Name | Meaning |
|---|---|
| `x` | double vector, at most 8 mole fractions; its length sets the component count |
| `components` | cell array with one component struct per component (`critical`, `ideal`, `residual`) |
| `reducing` | struct with `t_r` and `rho_r` |
| `delta` | double scalar (`single` for `_f32`), reduced density |
| `tau` | double scalar (`single` for `_f32`), inverse reduced temperature |
| `pairs` | see the C layout in docs/c-api.md: a matrix of pair rows, or a cell array of structs for the departure pairs |

- **Result:** a struct with the fields `ideal_dx`, `residual_dx` (columns) and `out` (12 values: ideal then residual derivatives).
- **Errors:** An input is invalid (`InvalidInput`), or a value has no solution (`NoValue`). The thrown identifier is `ricemath:helmholtz:invalid_input` or `ricemath:helmholtz:no_value`.

## Measured inputs

Use this section when an input comes from a measurement with a known standard deviation.
The plain calls do not change. Plain numbers give the same result, type, bits and errors as before.
The functions that are in scope take a scalar struct with the fields `value` and `std_dev` in place of
any real-number input: `ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density`,
their `_dt` forms, `surface_tension`, `surface_tension_dt`, `melting_pressure`, `sublimation_pressure`,
`water_viscosity`, `water_viscosity_enhanced`, `water_conductivity` and `water_conductivity_enhanced`.
Plain numbers and structs can be mixed in any argument position. A plain number is exact.

```matlab
terms = [-4.0, 1.5; 1.25, 2.5; 0.75, 1.75];   % synthetic terms, not a real fluid
plain = ricemath.helmholtz.ancillary_pressure(terms, 250, 2e6, 200);               % a double
t = struct('value', 200, 'std_dev', 0.5);
measured = ricemath.helmholtz.ancillary_pressure(terms, 250, 2e6, t);              % a struct
% measured.value equals plain (same bits); measured.std_dev is the deviation of the pressure
% measured.gradient is a column with one slope for each input, in argument order
% measured.unavailable is a struct with one field for each output that has no value
```

The call treats the inputs as independent and adds their variances:
`std_dev^2 = sum(gradient .* [s1; s2; ...]).^2`, where each `s` is the `std_dev` of that input
(zero for a plain number). An input with `std_dev` 0 is exact. A struct array, or a negative, infinite
or NaN `std_dev`, throws an error that names the scalar-struct requirement or `std_dev`.
A temperature deviation is a difference, so the unit is kelvin and not an absolute value.

Two results that share a cause are not independent. Use the gradient to add the correlation yourself.
For two temperatures with correlation `rho`, the variance of the difference of two pressures is
`g1^2 s1^2 + g2^2 s2^2 - 2 rho g1 g2 s1 s2`:

```matlab
a = ricemath.helmholtz.ancillary_pressure(terms, 250, 2e6, struct('value', 200, 'std_dev', 0.5));
b = ricemath.helmholtz.ancillary_pressure(terms, 250, 2e6, struct('value', 210, 'std_dev', 0.5));
rho = 0.8;
g1 = a.gradient(end); g2 = b.gradient(end);
variance = (g1 * 0.5)^2 + (g2 * 0.5)^2 - 2 * rho * g1 * g2 * 0.5 * 0.5;
```

A two-deviation interval of an input that leaves its range still returns the full result. MATLAB then
warns with the identifier `ricemath:helmholtz:near_limit` and the name of the input.
Near a seam of the formula, the call reports a larger deviation and the warning with the same identifier.
When the seam is too near for a safe result, the affected outputs are `NaN` and `unavailable` holds the
reasons. A call with one output, or with every output unavailable, throws `ricemath:helmholtz:unavailable`.

A RiceMath Uncertain handle that was encoded as a `double` cannot be recognized: the call sees only a plain
number and treats it as exact. Pass a struct with `value` and `std_dev` instead.

## Errors

There are two ways to get an error.

- `result = f(...)` throws a MATLAB error for a C status. The identifier is `ricemath:helmholtz:<kind>`. The kinds are `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` and `unknown_error`. The message is the text of the C error. Catch it with `try` and `catch err`, then read `err.identifier`.
- `[result, err] = f(...)` never throws for a C status. `result` is empty. `err` is a struct with `status`, `kind_name`, `message`, `field` and `reason`. It also has the detail fields `expected`, `found`, `index`, `expected_value` and `found_value` when the C error sets them. On success `err` is empty.

```matlab
try
    ricemath.helmholtz.power_terms([], -1, 1);
catch err
    disp(err.identifier)
end
```

The error `invalid_input` means an argument breaks its limits: the message names it. `no_value` means no finite answer exists. `no_convergence` means a solver did not meet its stop rule: change the starting values or the search range.

## Number types

- A `double` input gives a `double` result. The result has the same 64 bits as the Rust result.
- The `_f32` form takes and returns `single`. The result has the same 32 bits as the Rust single-precision result.
- A term list is a numeric matrix. A struct holds the fluid and its coefficient lists. A result of several values is a column vector.
- Print with `num2hex` to compare bits.

## Accuracy

The result is the Rust result, bit for bit. The replay test runs every row of the Rust test data through the MEX gateway and compares the bits, the codes and the detail fields. The largest difference is none: all bits are equal. How well a model fits a real substance depends on your coefficients: check the model range yourself.

### Water call examples

```matlab
mu = ricemath.helmholtz.water_viscosity(298.15, 998);
lambda = ricemath.helmholtz.water_conductivity(298.15, 998);
mu_enhanced = ricemath.helmholtz.water_viscosity_enhanced(298.15, 998, 0, 0);
critical = struct('cp', 4200, 'cv', 4000, 'viscosity', .001, ...
                  'drho_dp', 0, 'drho_dp_ref', 0);
lambda_enhanced = ricemath.helmholtz.water_conductivity_enhanced(298.15, 998, critical);
p_melt = ricemath.helmholtz.melting_pressure(0, 260);
range = ricemath.helmholtz.melting_range(0);
p_sub = ricemath.helmholtz.sublimation_pressure(230);
```

The critical inputs are illustrative caller data. The tests check these results:

```text
viscosity = 0.00088973510015
enhanced viscosity = 0.00088973510015
conductivity = 0.607712867588
enhanced conductivity = 0.607712867588
melting pressure = 138268113.002
sublimation pressure = 8.94735274019
melting lower = 251.165
melting upper = 273.16
```

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

- **0.1.1:** the MATLAB and Octave binding is not released. It is in the repository only. Build it from a checkout as shown above.
- **0.1.0:** the Rust library came first. The MATLAB and Octave binding is not part of it.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Ordinary water

Functions: `water_viscosity`, `water_viscosity_enhanced`, `water_conductivity`,
`water_conductivity_enhanced`, `melting_pressure`, `melting_range`, `sublimation_pressure`.


Call `ricemath.helmholtz.water_viscosity(t, rho)` for Pa s or
`ricemath.helmholtz.water_conductivity(t, rho)` for W/(m K). Inputs are K and
**kg/m³**, finite with t > 0 and rho >= 0. These calls omit critical enhancement.
Then use `water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref)` or
`water_conductivity_enhanced(t, rho, critical)`. The critical struct has cp, cv
in J/(kg K), viscosity in Pa s, drho_dp and drho_dp_ref in kg/(m³ Pa).
Require cp >= cv > 0, viscosity > 0, derivatives >= 0. Reference derivatives are
at 970.644 K and the same density. EOS inputs, pressure limits and phase stability
are caller responsibilities.

`melting_pressure(ice, t)` returns Pa, `melting_range(ice)` returns the lower and
upper K bounds, and `sublimation_pressure(t)` returns Pa for 50–273.16 K.
Ice codes 0–4 mean Ih, III, V, VI, VII; melting temperatures must be within the
returned inclusive range. Append `_f32` and use single inputs for float calls:
`water_viscosity_f32`, `water_viscosity_enhanced_f32`, `water_conductivity_f32`,
`water_conductivity_enhanced_f32`, `melting_pressure_f32`, `melting_range_f32`,
and `sublimation_pressure_f32`.
Invalid inputs raise `ricemath:helmholtz:invalid_input`; nonfinite results raise
`ricemath:helmholtz:no_value`. Request two outputs to receive the error record.


## Technical notes

The folder `matlab/` calls the C library of the [C API page](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) through one MEX gateway. The maths stays in the Rust core: every result has the bits of the Rust result, and every error has the same status, kind and detail fields. The functions are in the package `ricemath.helmholtz`, in `matlab/generated/+ricemath/+helmholtz/`. There is no File Exchange upload and no package server.

The Octave package holds `matlab/src`, `matlab/generated/+ricemath`, the MEX file, `DESCRIPTION`, an `INDEX` written from the function list, and both licence files. `checkcode` on the MATLAB side is a step for the owner (decision D54).

The gate runs these steps for `matlab/`:

- `python3 -I tools/matlab/gen_mex.py --check`: the generated files match the C header.
- `mh_style`, `mh_lint` and `mh_metric` of miss_hit, with `matlab/miss_hit.cfg`.
- The C lint of `matlab/src/mex_core.c` (gcc warnings, clang-tidy and cppcheck).
- The `mkoctfile --mex` build, then `matlab/tests/run_tests.m`, which runs every `matlab/tests/test_*.m`. The replay test runs every fixture row and compares bits, codes and detail fields.

The package test builds, installs, loads and uninstalls in a separate Octave process with a temporary prefix and package list. It checks that source files and the test runner's paths and package settings stay unchanged.

An exception to a miss_hit rule needs a reason on the same line: `% mh:ignore_style -- <reason>` and `pragma Justify(mh_metric, "<metric>", "<reason>");`. A new test is a `%!test` block in a file `matlab/tests/test_<name>.m`.

### Example script

The script `matlab/examples/example.m` is the program in the Quick start. A test runs it and compares its output with the Quick start block.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
