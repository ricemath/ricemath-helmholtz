# MATLAB and Octave

The folder `matlab/` calls the C library of [docs/c-api.md](c-api.md) through one MEX gateway.
The maths stays in the Rust core: every result has the bits of the Rust result, and every error has the same status, kind and detail fields.
The functions are in the package `ricemath.helmholtz`, in `matlab/generated/+ricemath/+helmholtz/`.

## Status

The MATLAB and Octave binding is not published.
There is no File Exchange upload and no package server.
Build it from the source tree as shown below.

## Build with Octave

From the repository root, build the C library and the MEX file:

```sh
cargo build --release -p ricemath-helmholtz-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_helmholtz_mex.mex
```

Then put the folders on the path:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package instead, build the tarball and install it:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_helmholtz_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-helmholtz-0.1.0.tar.gz
pkg load ricemath-helmholtz
```

`build_pkg(out_dir, mex_file)` writes only below `out_dir`.
The package holds `matlab/src`, `matlab/generated/+ricemath`, the MEX file, `DESCRIPTION`, an `INDEX` written from the function list, and both licence files.

## Build with MATLAB

Build the C library as above, then in MATLAB:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_helmholtz_capi.a
```

The gate does not run this step, because the build host has no MATLAB licence.
`checkcode` on the MATLAB side is a step for the owner (decision D54).

## API

Each function has a double form `name` and a single form `name_f32` (the single form takes and returns `single`).
The C export of `name` is `rm_helmholtz_name`.
In the columns below, `fluid`, `ideal` and `residual` are structs, `terms`-like arguments are numeric arrays (one row per term), and all other arguments are scalars; see [docs/c-api.md](c-api.md) for the fields.
A column result is a numeric column of the fields of the C result struct in their C order.

| MATLAB call | Arguments | Result |
| --- | --- | --- |
| `alpha0`, `alpha0_f32` | `ideal, delta, tau` | column |
| `alphar`, `alphar_f32` | `residual, delta, tau` | column |
| `power_terms`, `power_terms_f32` | `terms, delta, tau` | column |
| `gauss_terms`, `gauss_terms_f32` | `terms, delta, tau` | column |
| `nonanalytic_terms`, `nonanalytic_terms_f32` | `terms, delta, tau` | column |
| `double_exp_terms`, `double_exp_terms_f32` | `terms, delta, tau` | column |
| `sinh_cosh_terms`, `sinh_cosh_terms_f32` | `sinh, cosh, tau` | column |
| `ancillary_pressure`, `ancillary_pressure_f32` | `terms, t_crit, p_crit, t` | scalar |
| `ancillary_liquid_density`, `ancillary_liquid_density_f32` | `terms, t_crit, rho_crit, t` | scalar |
| `ancillary_vapor_density`, `ancillary_vapor_density_f32` | `terms, t_crit, rho_crit, t` | scalar |
| `ancillary_pressure_dt`, `ancillary_pressure_dt_f32` | `terms, t_crit, p_crit, t` | scalar |
| `ancillary_liquid_density_dt`, `ancillary_liquid_density_dt_f32` | `terms, t_crit, rho_crit, t` | scalar |
| `ancillary_vapor_density_dt`, `ancillary_vapor_density_dt_f32` | `terms, t_crit, rho_crit, t` | scalar |
| `ancillary_temperature`, `ancillary_temperature_f32` | `terms, t_crit, p_crit, t_min, p` | scalar |
| `surface_tension`, `surface_tension_f32` | `terms, t_crit, t` | scalar |
| `surface_tension_dt`, `surface_tension_dt_f32` | `terms, t_crit, t` | scalar |
| `state`, `state_f32` | `fluid, t, rho` | column |
| `state_derived`, `state_derived_f32` | `fluid, t, rho` | column |
| `density_pt`, `density_pt_f32` | `fluid, p, t, phase` | scalar |
| `flash_pt`, `flash_pt_f32` | `fluid, p, t` | column |
| `flash_ph`, `flash_ph_f32` | `fluid, p, h, t_lo, t_hi` | column |
| `flash_ps`, `flash_ps_f32` | `fluid, p, s, t_lo, t_hi` | column |
| `flash_pq`, `flash_pq_f32` | `fluid, p, quality, t0, rho_l0, vapor_start` | column |
| `flash_tq`, `flash_tq_f32` | `fluid, t, quality, rho_l0, vapor_start` | column |
| `flash_trho`, `flash_trho_f32` | `fluid, t, rho, rho_l0, vapor_start` | column |
| `saturation_p`, `saturation_p_f32` | `fluid, p, t0, rho_l0, vapor_start` | column |
| `saturation_t`, `saturation_t_f32` | `fluid, t, rho_l0, vapor_start` | column |
| `saturation_p_from_ancillary`, `saturation_p_from_ancillary_f32` | `fluid, pressure, liquid, vapor, t_min, p` | column |
| `saturation_slopes`, `saturation_slopes_f32` | `fluid, t, liquid0, vapor0` | column |
| `vaporization`, `vaporization_f32` | `fluid, t, rho_l0, rho_v0` | column |
| `spinodal_densities`, `spinodal_densities_f32` | `fluid, t` | column |
| `boyle_temperature`, `boyle_temperature_f32` | `fluid, t_lo, t_hi` | scalar |
| `joule_thomson_zero_density`, `joule_thomson_zero_density_f32` | `fluid, t` | scalar |
| `joule_thomson_inversion_zero_density`, `joule_thomson_inversion_zero_density_f32` | `fluid, t_lo, t_hi` | scalar |
| `virial_b`, `virial_b_f32` | `fluid, t` | scalar |
| `virial_b_dt`, `virial_b_dt_f32` | `fluid, t` | scalar |
| `virial_c`, `virial_c_f32` | `fluid, t` | scalar |
| `version` | none | character row with the library version |
| `error_kind` | `code` | `int32` array of the low-byte kinds, with the input shape |
| `error_kind_name` | `code` | character row for a scalar; cell array with the input shape otherwise |

The two output forms:

- `result = f(...)` throws an error for a C status. The identifier is `ricemath:helmholtz:<kind>`, for example `ricemath:helmholtz:invalid_input`. The message is the Display text of the C error.
- `[result, err] = f(...)` never throws for a C status. `result` is empty and `err` is a struct with `status`, `kind_name`, `message`, `field` and `reason`, and the detail fields `expected`, `found`, `index`, `expected_value` and `found_value` when the C error sets them.
  On success `err` is empty.

## Bits

A `double` result has the 64 bits of the Rust result, and a `single` result has the 32 bits.
Print with `num2hex` to compare bits.

## Lint and tests

The gate runs these steps for `matlab/`:

- `python3 -I tools/matlab/gen_mex.py --check`: the generated files match the C header.
- `mh_style`, `mh_lint` and `mh_metric` of miss_hit, with `matlab/miss_hit.cfg`.
- The C lint of `matlab/src/mex_core.c` (gcc warnings, clang-tidy and cppcheck).
- The `mkoctfile --mex` build, then `matlab/tests/run_tests.m`, which runs every `matlab/tests/test_*.m`. The replay test runs every fixture row and compares bits, codes and detail fields.

The package test builds, installs, loads and uninstalls in a separate Octave process with a temporary prefix and package list.
It checks that source files and the test runner's paths and package settings stay unchanged.

An exception to a miss_hit rule needs a reason on the same line: `% mh:ignore_style -- <reason>` and `pragma Justify(mh_metric, "<metric>", "<reason>");`.
A new test is a `%!test` block in a file `matlab/tests/test_<name>.m`.

## Example

The script `matlab/examples/example.m`:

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

Its output:

<!-- expected output of matlab/examples/example.m -->
```text
version 0.1.0
ancillary_pressure 2342650.16434
ancillary_liquid_density 5006.5591118
surface_tension -0.49934408882
power_terms 0.28557042847 0.403542305138 -0.0791349391594 0.574255851743 -0.0406945870112 -0.123826636055
error: empty 1 status 769 kind invalid_input
message: invalid input delta: must be finite and at least 0
```
