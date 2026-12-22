# ricemath-helmholtz, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

## Install

The MATLAB and Octave binding is in this repository only. It is in no package registry and has no File Exchange upload. Build it from a checkout. It needs Rust (`cargo`) and a C compiler. Octave users need `mkoctfile`. MATLAB users need `me <<cut 79 chars by kit>>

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
- **Surface tension
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 86967 bytes)
