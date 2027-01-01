# ricemath-helmholtz, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

This page describes the C library in `capi/`. It is a thin layer over the Rust crate and has no formulas of its own.
It has a C99 header, `ricemath_helmholtz.h`. The same header also works in C++.
The library has a static form and a shared form.

## Number types

The plain functions use `double`. Add `_f32` for `float` inputs, coefficient
records and results. Add `_ratio` to pass each scalar real input as
`rm_ratio { int64_t num; int64_t den; }`. Add `_i64` for `int64_t` scalar inputs.
An `int32_t` fits in `_i64` without loss. C silently converts an `int64_t` to
`double`, including above 2^53; `_i64` checks that conversion and reports an error
if it loses an integer. `_ratio` also refuses an integer ratio that `double`
cannot represent, even if the numerator and denominator have a common factor.
A zero denominator is an error. Negative denominators are accepted.

The [shared number-form list](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/number-forms.tsv) marks all current ratio results
as rounded: these forms return the plain `double` result or output record.
They round each noninteger input ratio once to `double`. The current list has
no exact-result formula. No exact-result export is declared. Coefficient arrays
and input records keep their existing `double` layouts for `_ratio` and `_i64`;
the library uses caller storage and fixed stack buffers. Output and detail
ownership, error codes and units follow the plain call. On an error, output
stays unchanged. A value above the finite `float` range cannot be passed as a
finite `_f32` input: infinity is rejected by the input checks.

For example, the three calls below compute sublimation pressure at 260 K.
All three return code 0. The executable example is
[`number_types.c`](https://github.com/ricemath/ricemath-helmholtz/blob/main/capi/examples/number_types.c).

```c
float single = 0;
double ratio = 0, integer = 0;
rm_ratio temperature = {260, 1};
rm_helmholtz_sublimation_pressure_f32(260.0f, &single, NULL);
rm_helmholtz_sublimation_pressure_ratio(temperature, &ratio, NULL);
rm_helmholtz_sublimation_pressure_i64(INT64_C(260), &integer, NULL);
```

Printed with six significant digits, the outputs are:

```text
f32: 195.801 Pa
ratio: 195.802 Pa
i64: 195.802 Pa
```

No ratio or integer form exists for `melting_range`, which has no real input,
or for `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure` and
`mixture_alpha_departure`, whose array and nested output forms are excluded
by the shared list. `ancillary_liquid_density_batch` and `surface_tension_batch`
have no C binding: their per-element result arrays have no current C layout.
`gerg_terms` has no direct C binding; the existing mixture departure interface
carries GERG terms. `check_correlation` and `propagate` have no standalone C
binding: the uncertainty interface supplies propagation through its existing
functions. `batch_kernel` and `force_scalar_kernel` are Rust dispatch helpers,
with no real inputs and no C entry point. These absent bindings have no C
number forms. A dash in the shared list never adds a C export.

## Install

Use a prebuilt archive from GitHub Releases, or build from a checkout.
The C library is in no package registry.

Build the static and shared host libraries from the checkout root:

```sh
cargo build --release -p ricemath-helmholtz-capi
```

Include `ricemath_helmholtz.h` in your C99 program. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link to the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_helmholtz_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the target toolchain and build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-helmholtz-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

That artifact includes a panic handler that loops. Link only one Rust static
library into the firmware. Size the stack for the fixed term buffers as well as
the solver; measure stack use in your release configuration before deployment.

The checked-in header is generated from `capi/src/lib.rs`:

```sh
python3 -I tools/gen_capi.py
```

Use that header for
field layouts and prototypes rather than writing declarations yourself.
`rm_helmholtz_version()` returns a static NUL-terminated core version string.
Do not free it or the strings returned by `rm_helmholtz_error_kind_name`.

- Supported compilers: any C99 compiler. The examples use `cc`.
- Supported platforms: Linux for the commands above. The build needs a Rust toolchain.
- The include line is `#include "ricemath_helmholtz.h"`.

## Prebuilt archives

Download the archives from [GitHub Releases](https://github.com/ricemath/ricemath-helmholtz/releases).
The archive name is `ricemath-helmholtz-capi-<version>-<target>.tar.gz`.
Windows archives use `ricemath-helmholtz-capi-<version>-<target>.zip`.

| Archive name ends with | Processor | Use |
|---|---|---|
| `<target>` (no level) | Baseline of the target | Normal archive. Recommended. |
| `aarch64-pc-windows-msvc` | Windows ARM64 (MSVC) | Normal archive for Windows on ARM64 |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 with AVX2 | Optional level build |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 with AVX-512 | Optional level build |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 with AVX2 | Optional level build |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 with AVX-512 | Optional level build |

The normal archives are listed first. There is one for each of these targets:
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`,
`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`. Linux, macOS and Windows hosts use the same names,
with `.tar.gz` for Linux and macOS and `.zip` for Windows.
A level archive is named `ricemath-helmholtz-capi-<version>-<target>-<level>`.
Level builds do not use fused multiply-add, so their results have the same bits as the normal archive.
Before an archive is packed, the release checks the results of its library against the normal build.
A processor without AVX-512 cannot run the v4 build: then the release text has the line `<target> x86-64-v4: built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
It lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program stops on a processor below the level of its archive. If you are not sure, use the normal archive.

Each archive has one folder with the same name as the archive, without its extension.
The folder contains `include/ricemath_helmholtz.h`, `lib/`, `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Unix archives contain a shared library and a static library. The shared library names itself (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it through an rpath set at link time or through a standard folder such as `/usr/local/lib`.
Windows archives contain the DLL and its `.dll.lib` import library.
They also contain the static `.lib` library when the build produces it.
Use the import library to link to the DLL.
Keep the DLL in a directory on the program's library search path.

Download `SHA256SUMS.txt` and all ten archives from the same release into one directory.
Run this command in that directory before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
Use a SHA256 tool such as `sha256sum` on Windows too.
The workflow checks the tag version against both Rust package versions before it uploads files.
Tags start with `v` or `c-v`, followed by the version.
A manual workflow run produces workflow artifacts only.

## Quick start

This program finds the pressure and the heat capacity of a gas. Compile it as the Install part shows.
The coefficients are made up, so the numbers describe no real fluid.

```c
#include "ricemath_helmholtz.h"
#include <stdint.h>
#include <stdio.h>

/* Made-up coefficients, not a real fluid. */
static const rm_helmholtz_ideal_power no_power[1] = {{0, 0}};
static const rm_helmholtz_planck_einstein planck[] = {{1.2, 1.8}, {0.6, 4.7}};
static const rm_helmholtz_power_term power[] = {
    {0.35, 1, 0.25, 0, 0}, {-1.73, 1, 1.5, 0, 0}, {0.48, 2, 1.0, 0, 0},
    {-0.0993, 3, 0, 0, 0}, {0.001, 8, 0, 0, 0}, {-0.04, 2, 2, 1, 1},
    {0.015, 3, 3, 2, 1}, {-0.002, 1, 4, 3, 1.3}
};
static const rm_helmholtz_ideal ideal = {-3, 4.5, 2.5, no_power, 0, planck, 2};
static const rm_helmholtz_residual residual = {power, 8, NULL, 0, NULL, 0};
static const rm_helmholtz_fluid fluid = {
    400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000,
    {-3, 4.5, 2.5, no_power, 0, planck, 2},
    {power, 8, NULL, 0, NULL, 0}
};
static const rm_helmholtz_ancillary_term pressure_terms[] = {{-7, 1}, {-1.5, 1.5}};
static const rm_helmholtz_ancillary_term liquid_terms[] = {{1.8, 0.35}};
static const rm_helmholtz_ancillary_term vapor_terms[] = {{-2.5, 0.4}};

int main(void) {
    rm_helmholtz_state_values out = {0};
    int32_t code = rm_helmholtz_state(&fluid, 202.22665405273438, 0.5178604125976562, &out, NULL);
    if (code != 0) {
        return 1;
    }
    printf("p=%.9g Pa cp=%.9g J/(mol K)\n", out.p, out.cp);
    return 0;
}
```

```text
p=870.334256 Pa cp=32.9651313 J/(mol K)
```

This program shows an error. A bad input gives a status code that is not zero. A `detail` struct tells the cause.

```c
#include "ricemath_helmholtz.h"
#include <stdint.h>
#include <stdio.h>

/* Made-up coefficients, not a real fluid. */
static const rm_helmholtz_ideal_power no_power[1] = {{0, 0}};
static const rm_helmholtz_planck_einstein planck[] = {{1.2, 1.8}, {0.6, 4.7}};
static const rm_helmholtz_power_term power[] = {
    {0.35, 1, 0.25, 0, 0}, {-1.73, 1, 1.5, 0, 0}, {0.48, 2, 1.0, 0, 0},
    {-0.0993, 3, 0, 0, 0}, {0.001, 8, 0, 0, 0}, {-0.04, 2, 2, 1, 1},
    {0.015, 3, 3, 2, 1}, {-0.002, 1, 4, 3, 1.3}
};
static const rm_helmholtz_ideal ideal = {-3, 4.5, 2.5, no_power, 0, planck, 2};
static const rm_helmholtz_residual residual = {power, 8, NULL, 0, NULL, 0};
static const rm_helmholtz_fluid fluid = {
    400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000,
    {-3, 4.5, 2.5, no_power, 0, planck, 2},
    {power, 8, NULL, 0, NULL, 0}
};
static const rm_helmholtz_ancillary_term pressure_terms[] = {{-7, 1}, {-1.5, 1.5}};
static const rm_helmholtz_ancillary_term liquid_terms[] = {{1.8, 0.35}};
static const rm_helmholtz_ancillary_term vapor_terms[] = {{-2.5, 0.4}};

int main(void) {
    rm_helmholtz_state_values out = {0};
    rm_helmholtz_error_detail detail = {0};
    int32_t code = rm_helmholtz_state(&fluid, 202.22665405273438, -1, &out, &detail);
    printf("code=%d kind=%s argument=%d field=%s\n", (int)code,
        rm_helmholtz_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    printf("reason=%s\n", detail.reason);
    return 0;
}
```

```text
code=769 kind=invalid_input argument=2 field=rho
reason=must be finite and greater than 0
```

## Functions

All 37 numerical functions return an `int32_t` status code and write their result through the `out` pointer.
Each function has a `_f32` twin for single precision. Names below omit the prefix `rm_helmholtz_`.

| Function | What it does |
|---|---|
| [`alpha0`](#alpha0) | Finds the ideal-gas part of a substance model and how it changes. |
| [`alphar`](#alphar) | Finds the energy change caused by interactions between molecules. |
| [`power_terms`](#powerterms) | Finds the contribution of power terms to energy and its rates of change. |
| [`gauss_terms`](#gaussterms) | Finds the contribution of bell-shaped terms to energy and its rates of change. |
| [`nonanalytic_terms`](#nonanalyticterms) | Finds the contribution of critical-region terms to energy and its rates of change. |
| [`double_exp_terms`](#doubleexpterms) | Finds the contribution of density- and temperature-damped terms to energy and its rates of change. |
| [`sinh_cosh_terms`](#sinhcoshterms) | Finds extra ideal-gas energy terms used by some substance models. |
| [`state`](#state) | Finds pressure and other properties when you know temperature and density. |
| [`state_derived`](#statederived) | Finds how a substance responds to changes in temperature and pressure. |
| [`density_pt`](#densitypt) | Finds how much substance fits in a unit of space at a known pressure and temperature. |
| [`spinodal_densities`](#spinodaldensities) | Finds the density limits of the region where a uniform fluid loses mechanical stability. |
| [`flash_pt`](#flashpt) | Finds the stable state when you know pressure and temperature. |
| [`saturation_t`](#saturationt) | Finds the pressure at which a liquid boils at a given temperature. |
| [`saturation_t_from_spinodal`](#saturationtfromspinodal) | Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves. |
| [`saturation_t_from_ancillary`](#saturationtfromancillary) | Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits. |
| [`critical_point`](#criticalpoint) | Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model. |
| [`saturation_p`](#saturationp) | Finds the boiling temperature at a given pressure. |
| [`vaporization`](#vaporization) | Finds the heat needed to turn liquid into vapor at its boiling point. |
| [`saturation_slopes`](#saturationslopes) | Finds how liquid and vapor properties change as the boiling temperature changes. |
| [`flash_ph`](#flashph) | Finds temperature and density from pressure and enthalpy. |
| [`flash_ps`](#flashps) | Finds temperature and density from pressure and entropy. |
| [`flash_tq`](#flashtq) | Finds the properties of a boiling mixture when you know its temperature and vapor amount. |
| [`flash_pq`](#flashpq) | Finds the properties of a boiling mixture when you know its pressure and vapor amount. |
| [`flash_trho`](#flashtrho) | Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. |
| [`ancillary_pressure`](#ancillarypressure) | Estimates boiling pressure from your fitted coefficients. |
| [`ancillary_liquid_density`](#ancillaryliquiddensity) | Estimates boiling liquid density from your fitted coefficients. |
| [`ancillary_vapor_density`](#ancillaryvapordensity) | Estimates boiling vapor density from your fitted coefficients. |
| [`ancillary_pressure_dt`](#ancillarypressuredt) | Finds how a fitted boiling pressure changes with temperature. |
| [`ancillary_liquid_density_dt`](#ancillaryliquiddensitydt) | Finds how a fitted boiling liquid density changes with temperature. |
| [`ancillary_vapor_density_dt`](#ancillaryvapordensitydt) | Finds how a fitted boiling vapor density changes with temperature. |
| [`surface_tension`](#surfacetension) | Estimates the force along a liquid surface from your fitted data. |
| [`surface_tension_dt`](#surfacetensiondt) | Finds how surface tension changes as temperature rises. |
| [`ancillary_temperature`](#ancillarytemperature) | Finds a boiling temperature from a fitted pressure curve. |
| [`saturation_p_from_ancillary`](#saturationpfromancillary) | Finds a boiling state at a known pressure with fitted curves to supply the starting values. |
| [`virial_b`](#virialb) | Finds the first correction to ideal-gas behavior as density rises. |
| [`virial_c`](#virialc) | Finds the next correction to ideal-gas behavior at low density. |
| [`virial_b_dt`](#virialbdt) | Finds how the first low-density gas correction changes with temperature. |
| [`joule_thomson_zero_density`](#joulethomsonzerodensity) | Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. |
| [`boyle_temperature`](#boyletemperature) | Finds a temperature where the first low-density correction to ideal-gas behavior is zero. |
| [`joule_thomson_inversion_zero_density`](#joulethomsoninversionzerodensity) | Finds where a very dilute gas changes between cooling and warming during a pressure drop. |

### Names and arguments

`rm_helmholtz_<function>` uses `double` (Rust `f64`); the `_f32` suffix uses
`float` (Rust `f32`), including all coefficient and result structs.
Arguments follow the Rust function order, with each term slice replaced by a
pointer followed by a `size_t` length, then an `out` pointer, then an optional
`rm_helmholtz_error_detail *detail`. All 37 numerical functions return `int32_t`
status codes. The three fixed helpers `error_kind`, `error_kind_name` and
`version` have no detail argument.

### Caller structs

Below, names omit the `rm_helmholtz_` prefix. Each floating-point member uses the
precision of its struct; integer density and damping exponents are `uint32_t`.
Coefficients and reduced variables are dimensionless. These are the rules of
[src/fluid.rs](https://github.com/ricemath/ricemath-helmholtz/blob/main/src/fluid.rs), checked on every call that uses the data.

| Term struct | Fields and rules |
|---|---|
| `ideal_power` | `n`, `t`: finite, either sign; contributes `n tau^t`. |
| `planck_einstein` | `v`: finite; `theta`: finite and positive. |
| `power_term` | `n`, `t`: finite; `d`: 1 through 64; `l`: 0 through 64. `l = 0` means no damping and `gamma` is unused; otherwise `gamma` must be finite and positive. |
| `gauss_term` | `n`, `t`, `gamma`, `epsilon`: finite; `d`: 1 through 64; `eta`, `beta`: finite and nonnegative. |
| `nonanalytic_term` | All fields finite; `n`: either sign; `a >= 1`; `b > 0`; `0 < beta <= 0.5`; `big_a`, `big_b`, `big_c`, `big_d` positive. |
| `ancillary_term` | `n`: finite; `t`: finite and positive. |

`ideal` holds finite `a1` (entropy reference), `a2` (energy reference) and `c`
(coefficient of `ln(tau)`, with `c + 1 = cp0/R` without other terms).
Its `power`, `power_len` pair describes ideal power terms; `planck`, `planck_len`
describes Planck-Einstein terms. The base is
`ln(delta) + a1 + a2 tau + c ln(tau)`.

`residual` holds `power`, `power_len`; `gauss`, `gauss_len`; and `nonanalytic`,
`nonanalytic_len`. The residual sum is `(power + gauss) + nonanalytic`, in slice
order within each kind. Each array independently has at most 64 entries.
Nested arrays with zero length may be `NULL`; a top-level term-array argument
must be nonnull even at zero length. Nonempty arrays require readable storage.

`fluid` embeds `ideal` and `residual`, plus these eight finite positive constants:

| Field | Meaning and unit |
|---|---|
| `t_red` | Reducing temperature, K; `tau = t_red / T`. |
| `rho_red` | Reducing molar density, mol/m^3; `delta = rho / rho_red`. |
| `r` | Molar gas constant, J/(mol K). |
| `molar_mass` | Molar mass, kg/mol; used for sound speed. |
| `t_crit` | Critical temperature, K. |
| `p_crit` | Critical pressure, Pa. |
| `rho_crit` | Critical molar density, mol/m^3. |
| `rho_max` | Maximum solver search density, mol/m^3; must exceed `rho_crit`. |

These mathematical checks do not establish physical accuracy or the validity
range of a caller model.

### Results, phases and units

`derivs` holds `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`: reduced Helmholtz
energy and its plain first and second partial derivatives in delta and tau.
All are dimensionless, without multipliers of delta or tau.

`state_values` holds `p` (Pa), `z` (dimensionless), `u`, `h`, `a`, `g` (J/mol),
`s`, `cv`, `cp` (J/(mol K)), `w` (m/s), `dp_drho` (Pa m^3/mol), `dp_dt` (Pa/K)
and `ln_phi` (dimensionless).
`saturation_values` holds `p` (Pa), `rho_l`, `rho_v` (mol/m^3) and `iterations`
(`uint32_t`). `saturation_p_values` replaces `p` with `t` (K).
`flash_values` holds `phase` (`int32_t`), `rho` (mol/m^3) and a full `state`.

Density input codes are `RM_HELMHOLTZ_PHASE_LIQUID = 0` (largest mechanically
stable root), `RM_HELMHOLTZ_PHASE_VAPOR = 1` (smallest stable root), and
`RM_HELMHOLTZ_PHASE_STABLE = 2` (least Gibbs energy, vapor on a tie).
Flash output codes are `RM_HELMHOLTZ_FLASH_LIQUID = 0`,
`RM_HELMHOLTZ_FLASH_VAPOR = 1`, `RM_HELMHOLTZ_FLASH_SUPERCRITICAL = 2`.
Flash gives a single-phase state, with vapor on the saturation line.

The domain rules for each function are in its section.

### Set-up code of the examples

Every example below follows this set-up code. The made-up coefficients describe no real fluid.
Each example is the body of `main`, after this code.

```c
#include "ricemath_helmholtz.h"
#include <stdint.h>
#include <stdio.h>

/* Made-up coefficients, not a real fluid. */
static const rm_helmholtz_ideal_power no_power[1] = {{0, 0}};
static const rm_helmholtz_planck_einstein planck[] = {{1.2, 1.8}, {0.6, 4.7}};
static const rm_helmholtz_power_term power[] = {
    {0.35, 1, 0.25, 0, 0}, {-1.73, 1, 1.5, 0, 0}, {0.48, 2, 1.0, 0, 0},
    {-0.0993, 3, 0, 0, 0}, {0.001, 8, 0, 0, 0}, {-0.04, 2, 2, 1, 1},
    {0.015, 3, 3, 2, 1}, {-0.002, 1, 4, 3, 1.3}
};
static const rm_helmholtz_ideal ideal = {-3, 4.5, 2.5, no_power, 0, planck, 2};
static const rm_helmholtz_residual residual = {power, 8, NULL, 0, NULL, 0};
static const rm_helmholtz_fluid fluid = {
    400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000,
    {-3, 4.5, 2.5, no_power, 0, planck, 2},
    {power, 8, NULL, 0, NULL, 0}
};
static const rm_helmholtz_ancillary_term pressure_terms[] = {{-7, 1}, {-1.5, 1.5}};
static const rm_helmholtz_ancillary_term liquid_terms[] = {{1.8, 0.35}};
static const rm_helmholtz_ancillary_term vapor_terms[] = {{-2.5, 0.4}};
```

Not in this language: `Ideal::check`, `Residual::check`, `Fluid::check`, `Derivs::zero`, `Derivs::plus`, `Derivs::to_array`, `State::to_array`, `StateDerived::to_array`, `Float::from_f64`, `Float::to_f64`, `Float::from_u32`, `Float::abs`, `Float::sqrt`, `Float::exp`, `Float::exp_m1`, `Float::ln`, `Float::ln_1p`, `Float::powf`, `Float::powi`, `Float::mul_add`, `Float::is_finite`, `ancillary_liquid_density_batch`, `surface_tension_batch`, `batch_kernel`, `critical_point`, `saturation_t_from_ancillary`, `saturation_t_from_spinodal`, `gerg_terms`, `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure`, `mixture_alpha_departure`

The batch functions are in the Rust library only.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `rm_helmholtz_alpha0` returns an `int32_t` status code. Use `rm_helmholtz_alpha0_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_alpha0(const rm_helmholtz_ideal *ideal,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ideal` | `const rm_helmholtz_ideal *` | none | Ideal-gas part of the model | not null; fields follow the Caller structs rules |
| `delta` | `double` | none | Reduced density | finite and > 0 |
| `tau` | `double` | none | Reduced inverse temperature | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_alpha0(&ideal, 1, 1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=1.27769998 a_d=1 a_t=7.45363674
a_dd=-1 a_dt=0 a_tt=-3.54520361
```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `rm_helmholtz_alphar` returns an `int32_t` status code. Use `rm_helmholtz_alphar_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_alphar(const rm_helmholtz_residual *residual,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `residual` | `const rm_helmholtz_residual *` | none | Residual part of the model | not null; each array has at most 64 terms |
| `delta` | `double` | none | Reduced density | finite and ≥ 0 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_alphar(&residual, 1, 1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=-1.00804205 a_d=-0.717516302 a_t=-2.04255603
a_dd=0.413054986 a_dt=-1.55405304 a_tt=-1.36598697
```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `rm_helmholtz_power_terms` returns an `int32_t` status code. Use `rm_helmholtz_power_terms_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_power_terms(const rm_helmholtz_power_term *terms,
    size_t terms_len,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_power_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `delta` | `double` | none | Reduced density | finite and ≥ 0 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_power_term terms[] = {{0.35, 1, 0.25, 0, 0}, {-0.04, 2, 2, 1, 1}};
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_power_terms(terms, 2, 0.5, 1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=0.168934693 a_d=0.33180408 a_t=0.0316193868
a_dd=-0.0060653066 a_dt=0.0511081604 a_tt=-0.0449431132
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `rm_helmholtz_gauss_terms` returns an `int32_t` status code. Use `rm_helmholtz_gauss_terms_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_gauss_terms(const rm_helmholtz_gauss_term *terms,
    size_t terms_len,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_gauss_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `delta` | `double` | none | Reduced density | finite and ≥ 0 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_gauss_term terms[] = {{0.1, 1, 1, 1, 1, 1, 1}};
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_gauss_terms(terms, 1, 0.5, 1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=0.0389400392 a_d=0.116820117 a_t=0.0389400392
a_dd=0.116820117 a_dt=0.116820117 a_tt=-0.0778800783
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `rm_helmholtz_nonanalytic_terms` returns an `int32_t` status code. Use `rm_helmholtz_nonanalytic_terms_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_nonanalytic_terms(const rm_helmholtz_nonanalytic_term *terms,
    size_t terms_len,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_nonanalytic_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `delta` | `double` | none | Reduced density | finite and ≥ 0 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A zero internal critical factor, including `delta = tau = 1`, gives kind 2 (`no_value`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_nonanalytic_term terms[] = {{0.1, 3.5, 0.875, 0.3, 0.7, 0.3, 10, 275}};
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_nonanalytic_terms(terms, 1, 0.9, 1.1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=9.20515251e-05 a_d=0.000303868983 a_t=-0.00344668601
a_dd=-0.00136086771 a_dt=-0.0115530316 a_tt=0.0622118913
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `rm_helmholtz_double_exp_terms` returns an `int32_t` status code. Use `rm_helmholtz_double_exp_terms_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_double_exp_terms(const rm_helmholtz_double_exp_term *terms,
    size_t terms_len,
    double delta,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_double_exp_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `delta` | `double` | none | Reduced density | finite and ≥ 0 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_double_exp_term terms[] = {{0.1, 1, 1, 1, 1, 1, 1}};
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_double_exp_terms(terms, 1, 0.5, 1, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=0.011156508 a_d=0.011156508 a_t=0
a_dd=-0.033469524 a_dt=0 a_tt=-0.011156508
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `rm_helmholtz_sinh_cosh_terms` returns an `int32_t` status code. Use `rm_helmholtz_sinh_cosh_terms_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_sinh_cosh_terms(const rm_helmholtz_planck_einstein *sinh,
    size_t sinh_len,
    const rm_helmholtz_planck_einstein *cosh,
    size_t cosh_len,
    double tau,
    rm_helmholtz_derivs *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sinh` | `const rm_helmholtz_planck_einstein *` | none | Sinh terms (Planck-Einstein form) | not null, even at length 0; at most 64 terms |
| `sinh_len` | `size_t` | none | Number of sinh terms | 0 to 64 |
| `cosh` | `const rm_helmholtz_planck_einstein *` | none | Cosh terms (Planck-Einstein form) | not null, even at length 0; at most 64 terms |
| `cosh_len` | `size_t` | none | Number of cosh terms | 0 to 64 |
| `tau` | `double` | none | Reduced inverse temperature, `t_red` divided by T | finite and > 0 |
| `out` | `rm_helmholtz_derivs *` | none | Result: `rm_helmholtz_derivs` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_derivs`: `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`.

- **Errors:** An input breaks its stated rules (kind 1 (`invalid_input`)), or a value or derivative is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_planck_einstein sh_terms[] = {{1.1, 2.5}};
const rm_helmholtz_planck_einstein ch_terms[] = {{0.7, 3}};
rm_helmholtz_derivs out = {0};
int32_t code = rm_helmholtz_sinh_cosh_terms(sh_terms, 1, ch_terms, 1, 1.2, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("a=%.9g a_d=%.9g a_t=%.9g\n", out.a, out.a_d, out.a_t);
printf("a_dd=%.9g a_dt=%.9g a_tt=%.9g\n", out.a_dd, out.a_dt, out.a_tt);
```

```text
a=0.4994887 a_d=0 a_t=0.666800335
a_dd=0 a_dt=0 a_tt=-0.0872907785
```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `rm_helmholtz_state` returns an `int32_t` status code. Use `rm_helmholtz_state_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_state(const rm_helmholtz_fluid *fluid,
    double t,
    double rho,
    rm_helmholtz_state_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `rho` | `double` | mol/m³ | Molar density | finite and > 0 |
| `out` | `rm_helmholtz_state_values *` | none | Result: `rm_helmholtz_state_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_state_values`. A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_state_values`: `p`, `z`, `u`, `h`, `s`, `a`, `g`, `cv`, `cp`, `w`, `dp_drho`, `dp_dt`, `ln_phi`.

- **Errors:** A fluid field or input is invalid (kind 1 (`invalid_input`)); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_state_values out = {0};
int32_t code = rm_helmholtz_state(&fluid, 202.22665405273438, 0.5178604125976562, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("p=%.9g z=%.9g u=%.9g\n", out.p, out.z, out.u);
printf("h=%.9g s=%.9g a=%.9g\n", out.h, out.s, out.a);
printf("g=%.9g cv=%.9g cp=%.9g\n", out.g, out.cv, out.cp);
printf("w=%.9g dp_drho=%.9g dp_dt=%.9g\n", out.w, out.dp_drho, out.dp_dt);
printf("ln_phi=%.9g\n", out.ln_phi);
```

```text
p=870.334256 z=0.999541387 u=19379.3455
h=21059.9803 s=109.168492 a=-2697.43345
g=-1016.7986 cv=24.6381917 cp=32.9651313
w=212.019116 dp_drho=1679.86376 dp_dt=4.30698396
ln_phi=-0.000458516701
```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `rm_helmholtz_state_derived` returns an `int32_t` status code. Use `rm_helmholtz_state_derived_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_state_derived(const rm_helmholtz_fluid *fluid,
    double t,
    double rho,
    rm_helmholtz_state_derived_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `rho` | `double` | mol/m³ | Molar density | finite and > 0 |
| `out` | `rm_helmholtz_state_derived_values *` | none | Result: `rm_helmholtz_state_derived_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_state_derived_values`. A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_state_derived_values`: `kappa_t`, `alpha_p`, `mu_jt`, `kappa_s`, `gamma`, `kappa_isentropic`.

- **Errors:** A fluid field or input is invalid (kind 1 (`invalid_input`)); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (kind 2 (`no_value`)). A non-finite derived property also gives kind 2 (`no_value`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_state_derived_values out = {0};
int32_t code = rm_helmholtz_state_derived(&fluid, 202.22665405273438, 0.5178604125976562, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("kappa_t=%.9g alpha_p=%.9g mu_jt=%.9g\n", out.kappa_t, out.alpha_p, out.mu_jt);
printf("kappa_s=%.9g gamma=%.9g kappa_isentropic=%.9g\n", out.kappa_s, out.gamma, out.kappa_isentropic);
```

```text
kappa_t=0.00114951125 alpha_p=0.00495092651 mu_jt=7.08381366e-05
kappa_s=0.000859146539 gamma=1.33796878 kappa_isentropic=1.33735491
```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `rm_helmholtz_density_pt` returns an `int32_t` status code. Use `rm_helmholtz_density_pt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_density_pt(const rm_helmholtz_fluid *fluid,
    double p,
    double t,
    int32_t phase,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `t` | `double` | K | Temperature | finite and > 0 |
| `phase` | `int32_t` | none | Branch code | `RM_HELMHOLTZ_PHASE_LIQUID` (0), `RM_HELMHOLTZ_PHASE_VAPOR` (1) or `RM_HELMHOLTZ_PHASE_STABLE` (2) |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other. A failure leaves `*out` unchanged.

- **Errors:** A fluid field or input is invalid (kind 1 (`invalid_input`)), or neither branch finds an acceptable root (kind 2 (`no_value`)); energy evaluation errors also pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_density_pt(&fluid, 156325.375, 283.1173095703125, RM_HELMHOLTZ_PHASE_VAPOR, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=68.7896683
```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `rm_helmholtz_spinodal_densities` returns an `int32_t` status code. Use `rm_helmholtz_spinodal_densities_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_spinodal_densities(const rm_helmholtz_fluid *fluid,
    double t,
    rm_helmholtz_spinodal *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `rm_helmholtz_spinodal *` | none | Result: `rm_helmholtz_spinodal` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_spinodal`. Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_spinodal`: `rho_v`, `rho_l`.

- **Errors:** A fluid field or temperature is invalid (kind 1 (`invalid_input`)), no pressure-slope root is bracketed (kind 2 (`no_value`)), or the search does not converge (kind 3 (`no_convergence`)); energy errors pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_spinodal out = {0};
int32_t code = rm_helmholtz_spinodal_densities(&fluid, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("rho_v=%.9g rho_l=%.9g\n", out.rho_v, out.rho_l);
```

```text
rho_v=1364.50814 rho_l=7164.22405
```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `rm_helmholtz_flash_pt` returns an `int32_t` status code. Use `rm_helmholtz_flash_pt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_pt(const rm_helmholtz_fluid *fluid,
    double p,
    double t,
    rm_helmholtz_flash_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `rm_helmholtz_flash_values *` | none | Result: `rm_helmholtz_flash_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_flash_values`. A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_flash_values`: `phase`, `rho`, `state.p`, `state.z`, `state.u`, `state.h`, `state.s`, `state.a`, `state.g`, `state.cv`, `state.cp`, `state.w`, `state.dp_drho`, `state.dp_dt`, `state.ln_phi`.

- **Errors:** The input, density search or state calculation fails; passes on their kind 1 (`invalid_input`) and kind 2 (`no_value`) errors. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_flash_values out = {0};
int32_t code = rm_helmholtz_flash_pt(&fluid, 260542.28125, 283.1173095703125, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("phase=%d rho=%.9g state.p=%.9g\n", (int)out.phase, out.rho, out.state.p);
printf("state.z=%.9g state.u=%.9g state.h=%.9g\n", out.state.z, out.state.u, out.state.h);
printf("state.s=%.9g state.a=%.9g state.g=%.9g\n", out.state.s, out.state.a, out.state.g);
printf("state.cv=%.9g state.cp=%.9g state.w=%.9g\n", out.state.cv, out.state.cp, out.state.w);
printf("state.dp_drho=%.9g state.dp_dt=%.9g state.ln_phi=%.9g\n", out.state.dp_drho, out.state.dp_dt, out.state.ln_phi);
```

```text
phase=1 rho=117.607518 state.p=260542.281
state.z=0.941114609 state.u=21239.1155 state.h=23454.4695
state.s=72.4105819 state.a=738.42639 state.g=2953.78035
state.cv=27.5098277 state.cp=37.7257638 state.w=238.750567
state.dp_drho=2078.302 state.dp_dt=1018.46307 state.ln_phi=-0.0574120236
```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `rm_helmholtz_saturation_t` returns an `int32_t` status code. Use `rm_helmholtz_saturation_t_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_t(const rm_helmholtz_fluid *fluid,
    double t,
    double rho_l0,
    double vapor_start,
    rm_helmholtz_saturation_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor_start` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_saturation_values *` | none | Result: `rm_helmholtz_saturation_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_values`. A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_saturation_values`: `p`, `rho_l`, `rho_v`, `iterations`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_saturation_values out = {0};
int32_t code = rm_helmholtz_saturation_t(&fluid, 202.22665405273438, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("p=%.9g rho_l=%.9g rho_v=%.9g\n", out.p, out.rho_l, out.rho_v);
printf("iterations=%u\n", (unsigned)out.iterations);
```

```text
p=22852.1712 rho_l=10343.2762 rho_v=13.7585912
iterations=7
```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `rm_helmholtz_critical_point` returns an `int32_t` status code. Use `rm_helmholtz_critical_point_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_critical_point(const rm_helmholtz_fluid * fluid,
    double t0,
    double rho0,
    rm_helmholtz_critical_point_values * out,
    rm_helmholtz_error_detail * detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model | not null; constants finite and positive |
| `t0` | `double` | K | Start temperature | finite and > 0 |
| `rho0` | `double` | mol/m³ | Start density | finite, > 0 and at most `rho_max` |
| `out` | `rm_helmholtz_critical_point_values *` | none | Result | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_critical_point_values`. The critical temperature `t` in K, density `rho` in mol/m³, pressure `p` in Pa and the step count. A failure leaves `*out` unchanged.

- **Errors:** An input or fit term is invalid (kind 1 (`invalid_input`)), a required value is not finite or has no solution range (kind 2 (`no_value`)), or a solve does not converge (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). See Errors.

- **Example:**

```c
rm_helmholtz_critical_point_values c;
    if (rm_helmholtz_critical_point(&fluid, 400, 5000, &c, NULL) != 0) return 1;
    printf("t=%.8g rho=%.8g p=%.8g\n", c.t, c.rho, c.p);
```

```text
t=404.45328 rho=5178.6039 p=5036423.8
```

- **Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `rm_helmholtz_saturation_t_from_ancillary` returns an `int32_t` status code. Use `rm_helmholtz_saturation_t_from_ancillary_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_t_from_ancillary(const rm_helmholtz_fluid * fluid,
    const rm_helmholtz_ancillary_term * liquid,
    size_t liquid_len,
    const rm_helmholtz_ancillary_term * vapor,
    size_t vapor_len,
    double t,
    rm_helmholtz_saturation_values * out,
    rm_helmholtz_error_detail * detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite, `0 < t < fluid.t_crit` |
| `liquid` | `const rm_helmholtz_ancillary_term *` | mol/m³ | Liquid density fit terms | pairs `n, t` under the ancillary rules |
| `liquid_len` | `size_t` | none | Number of liquid terms | at most 64 |
| `vapor` | `const rm_helmholtz_ancillary_term *` | mol/m³ | Vapor density fit terms | pairs `n, t` under the ancillary rules |
| `vapor_len` | `size_t` | none | Number of vapor terms | at most 64 |
| `out` | `rm_helmholtz_saturation_values *` | none | Result | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_values`. Saturation pressure `p` in Pa, densities `rho_l, rho_v` in mol/m³ and the step count. A failure leaves `*out` unchanged.

- **Errors:** An input or fit term is invalid (kind 1 (`invalid_input`)), a required value is not finite or has no solution range (kind 2 (`no_value`)), or a solve does not converge (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). See Errors.

- **Example:**

```c
const rm_helmholtz_ancillary_term liquid[] = {{1.2, 0.35}};
    const rm_helmholtz_ancillary_term vapor[] = {{-6, 0.4}};
    rm_helmholtz_saturation_values s;
    if (rm_helmholtz_saturation_t_from_ancillary(&fluid, liquid, 1, vapor, 1, 242.67198181152344, &s, NULL) != 0) return 1;
    printf("p=%.8g rho_l=%.8g rho_v=%.8g\n", s.p, s.rho_l, s.rho_v);
```

```text
p=150249.89 rho_l=9708.2251 rho_v=78.47931
```

- **Method:** Evaluates both density fits, then runs the saturation solve at the temperature.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `rm_helmholtz_saturation_t_from_spinodal` returns an `int32_t` status code. Use `rm_helmholtz_saturation_t_from_spinodal_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_t_from_spinodal(const rm_helmholtz_fluid * fluid,
    double t,
    rm_helmholtz_saturation_values * out,
    rm_helmholtz_error_detail * detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite, `0 < t < fluid.t_crit` |
| `out` | `rm_helmholtz_saturation_values *` | none | Result | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_values`. Saturation pressure `p` in Pa, densities `rho_l, rho_v` in mol/m³ and the step count. A failure leaves `*out` unchanged.

- **Errors:** An input or fit term is invalid (kind 1 (`invalid_input`)), a required value is not finite or has no solution range (kind 2 (`no_value`)), or a solve does not converge (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). See Errors.

- **Example:**

```c
rm_helmholtz_saturation_values s;
    if (rm_helmholtz_saturation_t_from_spinodal(&fluid, 242.67198181152344, &s, NULL) != 0) return 1;
    printf("p=%.8g rho_l=%.8g rho_v=%.8g\n", s.p, s.rho_l, s.rho_v);
```

```text
p=150249.89 rho_l=9708.2251 rho_v=78.47931
```

- **Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then polishes the result.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `rm_helmholtz_saturation_p` returns an `int32_t` status code. Use `rm_helmholtz_saturation_p_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_p(const rm_helmholtz_fluid *fluid,
    double p,
    double t0,
    double rho_l0,
    double vapor_start,
    rm_helmholtz_saturation_p_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `t0` | `double` | K | Start value for the temperature | finite and below `t_crit` |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor_start` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_saturation_p_values *` | none | Result: `rm_helmholtz_saturation_p_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_p_values`. A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_saturation_p_values`: `t`, `rho_l`, `rho_v`, `iterations`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_saturation_p_values out = {0};
int32_t code = rm_helmholtz_saturation_p(&fluid, 22852.1672067771, 202, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g rho_l=%.9g rho_v=%.9g\n", out.t, out.rho_l, out.rho_v);
printf("iterations=%u\n", (unsigned)out.iterations);
```

```text
t=202.226651 rho_l=10343.2762 rho_v=13.758589
iterations=6
```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `rm_helmholtz_vaporization` returns an `int32_t` status code. Use `rm_helmholtz_vaporization_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_vaporization(const rm_helmholtz_fluid *fluid,
    double t,
    double rho_l0,
    double rho_v0,
    rm_helmholtz_vaporization_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `rho_v0` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_vaporization_values *` | none | Result: `rm_helmholtz_vaporization_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_vaporization_values`. A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_vaporization_values`: `sat.p`, `sat.rho_l`, `sat.rho_v`, `sat.iterations`, `dh`, `ds`, `dp_dt`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). Errors from either endpoint state also pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_vaporization_values out = {0};
int32_t code = rm_helmholtz_vaporization(&fluid, 202.22665405273438, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("sat.p=%.9g sat.rho_l=%.9g sat.rho_v=%.9g\n", out.sat.p, out.sat.rho_l, out.sat.rho_v);
printf("sat.iterations=%u dh=%.9g ds=%.9g\n", (unsigned)out.sat.iterations, out.dh, out.ds);
printf("dp_dt=%.9g\n", out.dp_dt);
```

```text
sat.p=22852.1712 sat.rho_l=10343.2762 sat.rho_v=13.7585912
sat.iterations=7 dh=19754.7155 ds=97.6860128
dp_dt=1345.81211
```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `rm_helmholtz_saturation_slopes` returns an `int32_t` status code. Use `rm_helmholtz_saturation_slopes_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_slopes(const rm_helmholtz_fluid *fluid,
    double t,
    double liquid0,
    double vapor0,
    rm_helmholtz_saturation_slopes_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `liquid0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor0` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_saturation_slopes_values *` | none | Result: `rm_helmholtz_saturation_slopes_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_slopes_values`. A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K). A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_saturation_slopes_values`: `vap.sat.p`, `vap.sat.rho_l`, `vap.sat.rho_v`, `vap.sat.iterations`, `vap.dh`, `vap.ds`, `vap.dp_dt`, `drho_l_dt`, `drho_v_dt`, `dh_l_dt`, `dh_v_dt`, `c_sat_l`, `c_sat_v`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). Endpoint state failures and non-finite slopes give kind 2 (`no_value`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_saturation_slopes_values out = {0};
int32_t code = rm_helmholtz_saturation_slopes(&fluid, 202.22665405273438, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("vap.sat.p=%.9g vap.sat.rho_l=%.9g vap.sat.rho_v=%.9g\n", out.vap.sat.p, out.vap.sat.rho_l, out.vap.sat.rho_v);
printf("vap.sat.iterations=%u vap.dh=%.9g vap.ds=%.9g\n", (unsigned)out.vap.sat.iterations, out.vap.dh, out.vap.ds);
printf("vap.dp_dt=%.9g drho_l_dt=%.9g drho_v_dt=%.9g\n", out.vap.dp_dt, out.drho_l_dt, out.drho_v_dt);
printf("dh_l_dt=%.9g dh_v_dt=%.9g c_sat_l=%.9g\n", out.dh_l_dt, out.dh_v_dt, out.c_sat_l);
printf("c_sat_v=%.9g\n", out.c_sat_v);
```

```text
vap.sat.p=22852.1712 vap.sat.rho_l=10343.2762 vap.sat.rho_v=13.7585912
vap.sat.iterations=7 vap.dh=19754.7155 vap.ds=97.6860128
vap.dp_dt=1345.81211 drho_l_dt=-16.5111031 drho_v_dt=0.750099984
dh_l_dt=107.186769 dh_v_dt=30.1667297 c_sat_l=107.056654
c_sat_v=-67.6493978
```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `rm_helmholtz_flash_ph` returns an `int32_t` status code. Use `rm_helmholtz_flash_ph_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_ph(const rm_helmholtz_fluid *fluid,
    double p,
    double h,
    double t_lo,
    double t_hi,
    rm_helmholtz_px_flash *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `h` | `double` | J/mol | Molar enthalpy | finite |
| `t_lo` | `double` | K | Lower end of the temperature search range | finite and > 0; below `t_hi` |
| `t_hi` | `double` | K | Upper end of the temperature search range | finite and above `t_lo` |
| `out` | `rm_helmholtz_px_flash *` | none | Result: `rm_helmholtz_px_flash` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_px_flash`. A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_px_flash`: `t`, `rho`, `quality`.

- **Errors:** An input is invalid (kind 1 (`invalid_input`)), the bracket does not contain an acceptable target (kind 2 (`no_value`)), or a called state or solver fails; exhausted iterations give kind 3 (`no_convergence`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_px_flash out = {0};
int32_t code = rm_helmholtz_flash_ph(&fluid, 870.334256345211, 21059.9803454158, 150, 400, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g rho=%.9g quality=%.9g\n", out.t, out.rho, out.quality);
```

```text
t=202.226655 rho=0.517860411 quality=nan
```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `rm_helmholtz_flash_ps` returns an `int32_t` status code. Use `rm_helmholtz_flash_ps_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_ps(const rm_helmholtz_fluid *fluid,
    double p,
    double s,
    double t_lo,
    double t_hi,
    rm_helmholtz_px_flash *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `s` | `double` | J/(mol K) | Molar entropy | finite |
| `t_lo` | `double` | K | Lower end of the temperature search range | finite and > 0; below `t_hi` |
| `t_hi` | `double` | K | Upper end of the temperature search range | finite and above `t_lo` |
| `out` | `rm_helmholtz_px_flash *` | none | Result: `rm_helmholtz_px_flash` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_px_flash`. A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_px_flash`: `t`, `rho`, `quality`.

- **Errors:** An input is invalid (kind 1 (`invalid_input`)), the bracket does not contain an acceptable target (kind 2 (`no_value`)), or a called state or solver fails; exhausted iterations give kind 3 (`no_convergence`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_px_flash out = {0};
int32_t code = rm_helmholtz_flash_ps(&fluid, 870.334256345211, 109.168492436946, 150, 400, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g rho=%.9g quality=%.9g\n", out.t, out.rho, out.quality);
```

```text
t=202.226655 rho=0.51786041 quality=nan
```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `rm_helmholtz_flash_tq` returns an `int32_t` status code. Use `rm_helmholtz_flash_tq_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_tq(const rm_helmholtz_fluid *fluid,
    double t,
    double quality,
    double rho_l0,
    double vapor_start,
    rm_helmholtz_quality_flash *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `quality` | `double` | none | Vapor fraction of the mixture | finite, 0 to 1 |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor_start` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_quality_flash *` | none | Result: `rm_helmholtz_quality_flash` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_quality_flash`. A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_quality_flash`: `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). Endpoint state errors also pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_quality_flash out = {0};
int32_t code = rm_helmholtz_flash_tq(&fluid, 202.22665405273438, 0.5, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g p=%.9g rho_l=%.9g\n", out.t, out.p, out.rho_l);
printf("rho_v=%.9g rho=%.9g u=%.9g\n", out.rho_v, out.rho, out.u);
printf("h=%.9g s=%.9g\n", out.h, out.s);
```

```text
t=202.226654 p=22852.1712 rho_l=10343.2762
rho_v=13.7585912 rho=27.4806277 u=10299.1343
h=11130.7081 s=32.994567
```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `rm_helmholtz_flash_pq` returns an `int32_t` status code. Use `rm_helmholtz_flash_pq_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_pq(const rm_helmholtz_fluid *fluid,
    double p,
    double quality,
    double t0,
    double rho_l0,
    double vapor_start,
    rm_helmholtz_quality_flash *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `quality` | `double` | none | Vapor fraction of the mixture | finite, 0 to 1 |
| `t0` | `double` | K | Start value for the temperature | finite and below `t_crit` |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor_start` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_quality_flash *` | none | Result: `rm_helmholtz_quality_flash` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_quality_flash`. A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_quality_flash`: `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). Endpoint state errors also pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_quality_flash out = {0};
int32_t code = rm_helmholtz_flash_pq(&fluid, 22852.1672067771, 0.5, 202, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g p=%.9g rho_l=%.9g\n", out.t, out.p, out.rho_l);
printf("rho_v=%.9g rho=%.9g u=%.9g\n", out.rho_v, out.rho, out.u);
printf("h=%.9g s=%.9g\n", out.h, out.s);
```

```text
t=202.226651 p=22852.1672 rho_l=10343.2762
rho_v=13.758589 rho=27.4806233 u=10299.1341
h=11130.7079 s=32.9945667
```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `rm_helmholtz_flash_trho` returns an `int32_t` status code. Use `rm_helmholtz_flash_trho_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_flash_trho(const rm_helmholtz_fluid *fluid,
    double t,
    double rho,
    double rho_l0,
    double vapor_start,
    rm_helmholtz_density_flash *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `rho` | `double` | mol/m³ | Molar density | finite and > 0 |
| `rho_l0` | `double` | mol/m³ | Start value for the liquid density | finite and > 0, and larger than the vapor start |
| `vapor_start` | `double` | mol/m³ | Start value for the vapor density | finite and > 0 |
| `out` | `rm_helmholtz_density_flash *` | none | Result: `rm_helmholtz_density_flash` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_density_flash`. A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_density_flash`: `phase`, `quality`, `state.p`, `state.z`, `state.u`, `state.h`, `state.s`, `state.a`, `state.g`, `state.cv`, `state.cp`, `state.w`, `state.dp_drho`, `state.dp_dt`, `state.ln_phi`, `flash.t`, `flash.p`, `flash.rho_l`, `flash.rho_v`, `flash.rho`, `flash.u`, `flash.h`, `flash.s`.

- **Errors:** A field or input is invalid (kind 1 (`invalid_input`)); a required value is not finite (kind 2 (`no_value`)); or the solver fails to converge to distinct phases (kind 3 (`no_convergence`)). State and quality calculations can also fail. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_density_flash out = {0};
int32_t code = rm_helmholtz_flash_trho(&fluid, 202.22665405273438, 5000, 10859.751953125, 12.384559631347656, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("phase=%d quality=%.9g state.p=%.9g\n", (int)out.phase, out.quality, out.state.p);
printf("state.z=%.9g state.u=%.9g state.h=%.9g\n", out.state.z, out.state.u, out.state.h);
printf("state.s=%.9g state.a=%.9g state.g=%.9g\n", out.state.s, out.state.a, out.state.g);
printf("state.cv=%.9g state.cp=%.9g state.w=%.9g\n", out.state.cv, out.state.cp, out.state.w);
printf("state.dp_drho=%.9g state.dp_dt=%.9g state.ln_phi=%.9g\n", out.state.dp_drho, out.state.dp_dt, out.state.ln_phi);
printf("flash.t=%.9g flash.p=%.9g flash.rho_l=%.9g\n", out.flash.t, out.flash.p, out.flash.rho_l);
printf("flash.rho_v=%.9g flash.rho=%.9g flash.u=%.9g\n", out.flash.rho_v, out.flash.rho, out.flash.u);
printf("flash.h=%.9g flash.s=%.9g\n", out.flash.h, out.flash.s);
```

```text
phase=1 quality=0.00142341503 state.p=0
state.z=0 state.u=0 state.h=0
state.s=0 state.a=0 state.g=0
state.cv=0 state.cp=0 state.w=0
state.dp_drho=0 state.dp_dt=0 state.ln_phi=0
flash.t=202.226654 flash.p=22852.1712 flash.rho_l=10343.2762
flash.rho_v=13.7585912 flash.rho=5000 flash.u=1276.89906
flash.h=1281.4695 flash.s=-15.7093917
```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `rm_helmholtz_ancillary_pressure` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_pressure_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_pressure(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double p_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `p_crit` | `double` | Pa | Critical pressure | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Pressure in Pa. This is a fitted estimate, not a phase-balance solve. A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_pressure(pressure_terms, 2, 404.4533, 5036424.5, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=337578.114
```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `rm_helmholtz_ancillary_liquid_density` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_liquid_density_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_liquid_density(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double rho_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `rho_crit` | `double` | mol/m³ | Critical molar density | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_liquid_density(liquid_terms, 1, 404.4533, 5178.604, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=10982.2917
```

- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `rm_helmholtz_ancillary_vapor_density` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_vapor_density_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_vapor_density(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double rho_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `rho_crit` | `double` | mol/m³ | Critical molar density | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_vapor_density(vapor_terms, 1, 404.4533, 5178.604, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=1209.09898
```

- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `rm_helmholtz_ancillary_pressure_dt` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_pressure_dt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_pressure_dt(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double p_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `p_crit` | `double` | Pa | Critical pressure | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Temperature slope in Pa/K. A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). At the critical temperature, an exponent below one can make the slope non-finite. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_pressure_dt(pressure_terms, 2, 404.4533, 5036424.5, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=12204.6689
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `rm_helmholtz_ancillary_liquid_density_dt` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_liquid_density_dt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_liquid_density_dt(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double rho_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `rho_crit` | `double` | mol/m³ | Critical molar density | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Temperature slope in mol/(m³ K). A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). At the critical temperature, an exponent below one can make the slope non-finite. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_liquid_density_dt(liquid_terms, 1, 404.4533, 5178.604, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=-19.4468789
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `rm_helmholtz_ancillary_vapor_density_dt` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_vapor_density_dt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_vapor_density_dt(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double rho_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `rho_crit` | `double` | mol/m³ | Critical molar density | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Temperature slope in mol/(m³ K). A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). At the critical temperature, an exponent below one can make the slope non-finite. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_vapor_density_dt(vapor_terms, 1, 404.4533, 5178.604, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=6.73536604
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `rm_helmholtz_surface_tension` returns an `int32_t` status code. Use `rm_helmholtz_surface_tension_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_surface_tension(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Surface tension in N/m; zero at the critical temperature. A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_ancillary_term terms[] = {{0.05, 1.2}};
double out = 0;
int32_t code = rm_helmholtz_surface_tension(terms, 1, 404.4533, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=0.00984996172
```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `rm_helmholtz_surface_tension_dt` returns an `int32_t` status code. Use `rm_helmholtz_surface_tension_dt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_surface_tension_dt(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `t` | `double` | K | Temperature | finite, `0 < t <= t_crit` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Surface-tension slope in N/(m K). A failure leaves `*out` unchanged.

- **Errors:** A coefficient or input is invalid (kind 1 (`invalid_input`)), or the result is not finite (kind 2 (`no_value`)). At the critical temperature, an exponent below one can make the slope non-finite. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
const rm_helmholtz_ancillary_term terms[] = {{0.05, 1.2}};
double out = 0;
int32_t code = rm_helmholtz_surface_tension_dt(terms, 1, 404.4533, 300, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=-0.000113160178
```

- **Method:** Differentiates the power sum with respect to temperature.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `rm_helmholtz_ancillary_temperature` returns an `int32_t` status code. Use `rm_helmholtz_ancillary_temperature_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_ancillary_temperature(const rm_helmholtz_ancillary_term *terms,
    size_t terms_len,
    double t_crit,
    double p_crit,
    double t_min,
    double p,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `const rm_helmholtz_ancillary_term *` | none | Array of terms | not null, even when `terms_len` is 0; at most 64 terms |
| `terms_len` | `size_t` | none | Number of terms in `terms` | 0 to 64 |
| `t_crit` | `double` | K | Critical temperature | finite and > 0 |
| `p_crit` | `double` | Pa | Critical pressure | finite and > 0 |
| `t_min` | `double` | K | Lowest temperature for the search | finite and > 0 |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Estimated temperature in K within `[t_min, t_crit]`. A failure leaves `*out` unchanged.

- **Errors:** An input or fit term is invalid (kind 1 (`invalid_input`)), target pressure is below the fitted lower endpoint or an evaluation is non-finite (kind 2 (`no_value`)), or 200 steps do not converge (kind 3 (`no_convergence`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_ancillary_temperature(pressure_terms, 2, 404.4533, 5036424.5, 150, 1000000, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=333.717859
```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `rm_helmholtz_saturation_p_from_ancillary` returns an `int32_t` status code. Use `rm_helmholtz_saturation_p_from_ancillary_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_saturation_p_from_ancillary(const rm_helmholtz_fluid *fluid,
    const rm_helmholtz_ancillary_term *pressure,
    size_t pressure_len,
    const rm_helmholtz_ancillary_term *liquid,
    size_t liquid_len,
    const rm_helmholtz_ancillary_term *vapor,
    size_t vapor_len,
    double t_min,
    double p,
    rm_helmholtz_saturation_p_values *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `pressure` | `const rm_helmholtz_ancillary_term *` | none | Ancillary pressure terms | not null, even at length 0; at most 64 terms |
| `pressure_len` | `size_t` | none | Number of pressure terms | 0 to 64 |
| `liquid` | `const rm_helmholtz_ancillary_term *` | none | Ancillary liquid density terms | not null, even at length 0; at most 64 terms |
| `liquid_len` | `size_t` | none | Number of liquid terms | 0 to 64 |
| `vapor` | `const rm_helmholtz_ancillary_term *` | none | Ancillary vapor density terms | not null, even at length 0; at most 64 terms |
| `vapor_len` | `size_t` | none | Number of vapor terms | 0 to 64 |
| `t_min` | `double` | K | Lowest temperature for the search | finite and > 0 |
| `p` | `double` | Pa | Pressure | finite and > 0 |
| `out` | `rm_helmholtz_saturation_p_values *` | none | Result: `rm_helmholtz_saturation_p_values` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `rm_helmholtz_saturation_p_values`. A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count. A failure leaves `*out` unchanged.

  Fields of `rm_helmholtz_saturation_p_values`: `t`, `rho_l`, `rho_v`, `iterations`.

- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates kind 1 (`invalid_input`), kind 2 (`no_value`) and kind 3 (`no_convergence`). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
rm_helmholtz_saturation_p_values out = {0};
int32_t code = rm_helmholtz_saturation_p_from_ancillary(&fluid, pressure_terms, 2, liquid_terms, 1, vapor_terms, 1, 150, 100000, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("t=%.9g rho_l=%.9g rho_v=%.9g\n", out.t, out.rho_l, out.rho_v);
printf("iterations=%u\n", (unsigned)out.iterations);
```

```text
t=232.222798 rho_l=9867.50336 rho_v=53.8270566
iterations=8
```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `rm_helmholtz_virial_b` returns an `int32_t` status code. Use `rm_helmholtz_virial_b_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_virial_b(const rm_helmholtz_fluid *fluid,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Second virial coefficient in m³/mol; either sign is allowed. A failure leaves `*out` unchanged.

- **Errors:** A fluid field or temperature is invalid (kind 1 (`invalid_input`)), or a required value is not finite (kind 2 (`no_value`)); energy errors pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_virial_b(&fluid, 200, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=-0.000901791287
```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `rm_helmholtz_virial_c` returns an `int32_t` status code. Use `rm_helmholtz_virial_c_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_virial_c(const rm_helmholtz_fluid *fluid,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Third virial coefficient in m⁶/mol²; either sign is allowed. A failure leaves `*out` unchanged.

- **Errors:** A fluid field or temperature is invalid (kind 1 (`invalid_input`)), or a required value is not finite (kind 2 (`no_value`)); energy errors pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_virial_c(&fluid, 200, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=6.4e-08
```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `rm_helmholtz_virial_b_dt` returns an `int32_t` status code. Use `rm_helmholtz_virial_b_dt_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_virial_b_dt(const rm_helmholtz_fluid *fluid,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Temperature derivative of the second virial coefficient in m³/(mol K). A failure leaves `*out` unchanged.

- **Errors:** A fluid field or temperature is invalid (kind 1 (`invalid_input`)), or a required value is not finite (kind 2 (`no_value`)); energy errors pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_virial_b_dt(&fluid, 200, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=7.36371277e-06
```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `rm_helmholtz_joule_thomson_zero_density` returns an `int32_t` status code. Use `rm_helmholtz_joule_thomson_zero_density_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_joule_thomson_zero_density(const rm_helmholtz_fluid *fluid,
    double t,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t` | `double` | K | Temperature | finite and > 0 |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. Limiting Joule-Thomson coefficient in K/Pa. A failure leaves `*out` unchanged.

- **Errors:** A fluid field or temperature is invalid (kind 1 (`invalid_input`)), or a required value is not finite (kind 2 (`no_value`)); energy errors pass through. A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_joule_thomson_zero_density(&fluid, 200, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=7.22368254e-05
```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `rm_helmholtz_boyle_temperature` returns an `int32_t` status code. Use `rm_helmholtz_boyle_temperature_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_boyle_temperature(const rm_helmholtz_fluid *fluid,
    double t_lo,
    double t_hi,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t_lo` | `double` | K | Lower end of the temperature search range | finite and > 0; below `t_hi` |
| `t_hi` | `double` | K | Upper end of the temperature search range | finite and above `t_lo` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. A root temperature in K within the bracket; the interval can contain more than one root. A failure leaves `*out` unchanged.

- **Errors:** A field or endpoint is invalid (kind 1 (`invalid_input`)), the endpoint signs agree without a zero, or a required value is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_boyle_temperature(&fluid, 200, 2000, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=1436.34536
```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `rm_helmholtz_joule_thomson_inversion_zero_density` returns an `int32_t` status code. Use `rm_helmholtz_joule_thomson_inversion_zero_density_f32` for single precision. It takes `float` arguments and the `_f32` structs.

```c
int32_t rm_helmholtz_joule_thomson_inversion_zero_density(const rm_helmholtz_fluid *fluid,
    double t_lo,
    double t_hi,
    double *out,
    rm_helmholtz_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `const rm_helmholtz_fluid *` | none | The whole model: constants, ideal part and residual part | not null; constants finite and positive |
| `t_lo` | `double` | K | Lower end of the temperature search range | finite and > 0; below `t_hi` |
| `t_hi` | `double` | K | Upper end of the temperature search range | finite and above `t_lo` |
| `out` | `double *` | none | Result: one `double` | not null; writable; no overlap with an input |
| `detail` | `rm_helmholtz_error_detail *` | none | Optional error detail | may be NULL; see Error details |

- **Result:** The function returns a status code. Zero means success. On success it writes `*out`, a `double`. A root temperature in K within the bracket; the interval can contain more than one root. A failure leaves `*out` unchanged.

- **Errors:** A field or endpoint is invalid (kind 1 (`invalid_input`)), the endpoint signs agree without a zero, or a required value is not finite (kind 2 (`no_value`)). A required null pointer gives kind 4 (`null_pointer`). Correct the argument that the status code names: `code / 256 - 1` is its position, and `detail->field` and `detail->reason` give the cause. See Errors.

- **Example:**

```c
double out = 0;
int32_t code = rm_helmholtz_joule_thomson_inversion_zero_density(&fluid, 300, 3000, &out, NULL);
if (code != 0) {
    printf("code=%d\n", (int)code);
    return 1;
}
printf("value=%.9g\n", out);
```

```text
value=2500.7752
```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

## Errors

### Status codes and pointer rules

Zero means success. An error is `kind + 256 * (k + 1)` when a C argument can
be identified, with `k` its zero-based position in the expanded C signature.
Thus pointer and length each occupy a position. Without a named argument the
code is just the kind, and `code / 256 - 1` is -1. On an error with a position,
that expression recovers `k`. Do not decode a success as an input error.

| Kind | Stable name | Meaning |
|---|---|---|
| 0 | `ok` | Success (`RM_HELMHOLTZ_OK`). |
| 1 | `invalid_input` | Non-finite input, domain violation, bad phase, or term limit. |
| 2 | `no_value` | No finite or admissible result. |
| 3 | `no_convergence` | Solver did not converge. |
| 4 | `null_pointer` | Required pointer is null. |
| 5 | `panic` | Internal Rust panic caught with the default `std` feature. |
| 6 | `unknown_error` | Error variant unknown to this C layer. |

These seven kind numbers and names are stable for bindings in other languages.
`rm_helmholtz_error_kind(code)` extracts `code & 255`;
`rm_helmholtz_error_kind_name(code)` returns the name for that kind, or `unknown`
for an unrecognized low byte. Errors in a fluid, ideal, residual or term field
have the position of the enclosing C argument, including excessive array
lengths. `rho_v0` is the core name for the C argument `vapor_start`.

Only success writes `*out`; errors leave it unchanged. Required pointers must
be nonnull, aligned, initialized and valid for the stated objects and lengths.
Outputs must be writable and disjoint from inputs. Overlap, dangling pointers,
misalignment and invalid lengths of storage are not checked and violate the
calling contract. Checks run in order: required null pointers, building and
checking structs, core evaluation, outputs on success, detail, return.

With `std`, an unwinding core panic becomes kind 5; this is not protection
against invalid C memory or an abort. Without `std`, calls do not catch panics;
the bare-metal panic handler loops. The numerical core returns typed errors
for its documented failure conditions.

The library stores no error state. Concurrent calls may share immutable fluid
and term data, with separate output and detail storage for each call in progress.

### Error details

`rm_helmholtz_error_detail` has one layout for f64 and f32: size 208 bytes,
with these fields and byte offsets:

| Field | C type | Offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. `set` contains presence bits:
`RM_HELMHOLTZ_DETAIL_EXPECTED = 1`, `RM_HELMHOLTZ_DETAIL_FOUND = 2`,
`RM_HELMHOLTZ_DETAIL_INDEX = 4`, `RM_HELMHOLTZ_DETAIL_EXPECTED_VALUE = 8`,
`RM_HELMHOLTZ_DETAIL_FOUND_VALUE = 16`. A numeric field without its bit is zero.
Currently only the term limit sets numeric fields: `expected` is 64 and
`found` is the supplied array length; the corresponding two bits are set.
It does not set a term index or numeric coefficient value.

`field` is the core name, for example `t_red` or `t` of a term; the code
identifies the enclosing C argument. C-layer failures use their fixed field
names. `rho_v0` names `vapor_start`. Text is UTF-8, NUL-terminated; `field`
holds at most 31 bytes. `reason` contains the core reason or a fixed C-layer
explanation, cut at a UTF-8 boundary to at most 127 bytes and always ending in
zero. Reason text crosses the boundary through this caller-owned struct.

Success writes all fields zero, including the text arrays. A null `detail`
is allowed and is never an error. A nonnull pointer must be aligned and
writable for the whole struct, exclusive to this call and overlap no other
argument. Use one struct for each call in progress; no global or thread-local
error record is used.

## Number types

The functions without a suffix use `double`. The functions with the suffix `_f32` use `float`, including all coefficient and result structs.
The `_f32` functions compute in 32 bits. The error detail struct is the same for both.
Integer density and damping exponents are `uint32_t`. Status codes are `int32_t`.
Units: temperature in K, pressure in Pa, molar density in mol/m³, molar energy in J/mol.

## Accuracy

Every result has the same bits as the Rust result at the same precision. The C layer has no formulas of its own.
The repository gate replays tables of results from the Rust core through the C functions, in both number sizes.
It compares every result bit and the error status.
The largest difference found is zero.
All measurements use made-up coefficients. They show no accuracy for a real fluid.

## Ordinary water

Call `rm_helmholtz_water_viscosity(t, rho, out, detail)` for viscosity in Pa s or
`rm_helmholtz_water_conductivity(t, rho, out, detail)` for conductivity in W/(m K).
Temperature is K, finite and > 0; density is **kg/m³**, finite and >= 0.
These calls omit enhancement. Then call
`rm_helmholtz_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref, out, detail)` or
`rm_helmholtz_water_conductivity_enhanced(t, rho, critical, out, detail)`.
The critical struct has cp, cv in J/(kg K), viscosity in Pa s, and drho_dp,
drho_dp_ref in kg/(m³ Pa); cp >= cv > 0, viscosity > 0, derivatives >= 0.
The reference derivative is at 970.644 K and the same density.
Pressure-dependent validity and stable phase checks belong to the caller.

`rm_helmholtz_melting_pressure(ice, t, out, detail)` returns Pa.
`rm_helmholtz_melting_range(ice, out, detail)` writes a
`rm_helmholtz_melting_range_values` with inclusive lo and hi bounds in K.
Ice codes 0–4 mean Ih, III, V, VI, VII. Melting t must lie in those bounds.
`rm_helmholtz_sublimation_pressure(t, out, detail)` returns Pa for 50–273.16 K.
All seven calls have an `_f32` twin using float inputs and results.
A required null pointer gives kind 4; invalid inputs give kind 1; a nonfinite
result gives kind 2. The detail identifies the C argument and core field.
Outputs are unchanged on failure; detail may be null. No callback is needed.

## Water example

Run this example from the repository root. The enhancement inputs are illustrative
caller data, not a water EOS calculation. Base calls come before enhanced calls.

```c
/* Ordinary water uses mass SI units and caller-supplied critical inputs. */
#include "ricemath_helmholtz.h"
#include <stdio.h>

int main(void) {
    double out = 0;
    rm_helmholtz_melting_range_values range = {0};
    const rm_helmholtz_water_conductivity_critical critical = {4200, 4000, .001, 0, 0};
    if (rm_helmholtz_water_viscosity(298.15, 998, &out, NULL) != 0) { return 1; }
    (void)printf("viscosity = %.12g Pa s\n", out);
    if (rm_helmholtz_water_viscosity_enhanced(298.15, 998, 0, 0, &out, NULL) != 0) { return 1; }
    (void)printf("enhanced viscosity = %.12g Pa s\n", out);
    if (rm_helmholtz_water_conductivity(298.15, 998, &out, NULL) != 0) { return 1; }
    (void)printf("conductivity = %.12g W/(m K)\n", out);
    if (rm_helmholtz_water_conductivity_enhanced(298.15, 998, &critical, &out, NULL) != 0) { return 1; }
    (void)printf("enhanced conductivity = %.12g W/(m K)\n", out);
    if (rm_helmholtz_melting_pressure(0, 260, &out, NULL) != 0) { return 1; }
    (void)printf("melting pressure = %.12g Pa\n", out);
    if (rm_helmholtz_melting_range(0, &range, NULL) != 0) { return 1; }
    (void)printf("melting range = %.12g to %.12g K\n", range.lo, range.hi);
    if (rm_helmholtz_sublimation_pressure(230, &out, NULL) != 0) { return 1; }
    (void)printf("sublimation pressure = %.12g Pa\n", out);
    return 0;
}
```

Output:

```text
viscosity = 0.00088973510015 Pa s
enhanced viscosity = 0.00088973510015 Pa s
conductivity = 0.607712867588 W/(m K)
enhanced conductivity = 0.607712867588 W/(m K)
melting pressure = 138268113.002 Pa
melting range = 251.165 to 273.16 K
sublimation pressure = 8.94735274019 Pa
```

## Measured calls (optional header)

Include `ricemath_helmholtz_uncertain.h` to get `rm_helmholtz_<name>_u` (double) and
`rm_helmholtz_<name>_f32_u` (float) for each function marked in scope in
[uncertainty-scope.md](uncertainty-scope.md): the water viscosity and conductivity functions, melting and
sublimation pressure, the six ancillary functions and the two surface tension functions. The argument order is the
plain order. Each real input becomes one `rm_measured` (value and std_dev) passed by value. The five critical
fields of `water_conductivity_enhanced` are the measured fields of `rm_helmholtz_water_conductivity_critical_u`.
The output is one `rm_measured_out` (value, std_dev, note); the error detail stays last.

Callers must inspect `note` after a call returns 0. A note of 0 is nothing to report. Else the note is kind plus
256 times the position of the input: kind 1 is `near_limit` (two standard deviations leave the input range, or a
seam is near), kind 2 is `unavailable` (value and std_dev are NaN). A call with a note still returns status 0.
`rm_helmholtz_note_text(note)` gives a static text. A negative, infinite or NaN std_dev returns status 7 with the
input position and the field `std_dev`. The output memory changes only when the call returns 0. The value has
the bits of the plain call, and all-exact inputs give a std_dev of 0. The `_propagate` forms take arrays, an
optional correlation table and give the gradient.

## Release notes

### 0.1.1 (C, 2026-12-08)

- You can build static and shared C libraries from a checkout. The C API offers both number sizes.
- The library contains no fluid data. You supply the coefficients.

The C library is in no package registry.
See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Numbers with an uncertainty

The optional header `ricemath_helmholtz_uncertain.h` ships in the release archive next to the plain header. A
program that only includes `ricemath_helmholtz.h` is unchanged and needs nothing new. Each input has the unit of
the plain call (K, kg/m3 and the others of the plain reference). A std_dev has the unit of its value; for a
temperature it is a temperature difference in K. A std_dev of 0 marks an exact input, and all-exact inputs give a
zero std_dev.

| Plain call | Measured call |
| --- | --- |
| `rm_helmholtz_water_viscosity(t, rho, &out, &detail)` | `rm_helmholtz_water_viscosity_u(t_m, rho_m, &out_m, &detail)` |
| `double out` | `rm_measured_out out_m` (value, std_dev, note) |
| inputs are `double` | inputs are `rm_measured` = `{value, std_dev}` |

The value of a measured call has the bits of the plain call. The status is 0 when the output is valid. Check `note`
after every status 0: a note of 0 is nothing to report, kind 1 `near_limit` is a warning (the value is valid), kind 2
`unavailable` means the value and std_dev are NaN. A warning is not a failure. A negative, infinite or NaN std_dev
returns status 7, and the output memory is unchanged on every error. The example calls both forms, handles each note
kind and shows a bad std_dev:

```c
/* Measured calls: a plain call and the same call with uncertainty, and the handling of note. */
#include <stdio.h>
#include "ricemath_helmholtz_uncertain.h"

/* Returns 0 when the output is valid (a warning is still valid), 1 when unavailable, -1 on error. */
static int show(const char *label, int32_t code, const rm_measured_out *out) {
    if (code != 0) {
        printf("%s error status=%d\n", label, (int)code);
        return -1;
    }
    if ((out->note & 255) == RM_HELMHOLTZ_NOTE_UNAVAILABLE) {
        printf("%s unavailable: %s\n", label, rm_helmholtz_note_text(out->note));
        return 1;
    }
    if (out->note != 0) {
        printf("%s value=%.9g std_dev=%.3g warning: %s\n", label, out->value, out->std_dev,
               rm_helmholtz_note_text(out->note));
    } else {
        printf("%s value=%.9g std_dev=%.3g\n", label, out->value, out->std_dev);
    }
    return 0;
}

int main(void) {
    double plain = 0.0;
    rm_measured_out out = {0.0, 0.0, 0};
    rm_helmholtz_error_detail detail;
    int32_t code = rm_helmholtz_water_viscosity(450.0, 800.0, &plain, &detail);
    printf("plain viscosity=%.9g\n", plain);
    if (code != 0) {
        return 1;
    }
    rm_measured t = {450.0, 0.5};
    rm_measured rho = {800.0, 4.0};
    code = rm_helmholtz_water_viscosity_u(t, rho, &out, &detail);
    if (show("measured viscosity", code, &out) < 0) {
        return 1;
    }
    /* Exact inputs: std_dev is zero. */
    rm_measured te = {450.0, 0.0};
    rm_measured rhoe = {800.0, 0.0};
    code = rm_helmholtz_water_viscosity_u(te, rhoe, &out, &detail);
    if (show("exact viscosity", code, &out) < 0) {
        return 1;
    }
    /* A temperature near the end of the range: the status is 0 and the note is a warning. */
    rm_measured edge = {251.165, 0.5};
    code = rm_helmholtz_melting_pressure_u(1, edge, &out, &detail);
    if (show("melting near limit", code, &out) < 0) {
        return 1;
    }
    /* A bad std_dev is an error: status 7 plus 256 times the input position, output unchanged. */
    rm_measured bad = {450.0, -1.0};
    code = rm_helmholtz_water_viscosity_u(bad, rho, &out, &detail);
    show("bad std_dev", code, &out);
    return (code & 255) == RM_HELMHOLTZ_BAD_STD_DEV ? 0 : 1;
}
```

The output of the example:

```text
plain viscosity=0.000122617258
measured viscosity value=0.000122617258 std_dev=1.23e-06
exact viscosity value=0.000122617258 std_dev=0
melting near limit value=208566000 std_dev=7.47e+06 warning: near_limit: the value plus or minus 2 standard deviations leaves the range of the input, or a seam is near
bad std_dev error status=263
```

### Linked-input form

The lower-level `_propagate` form takes arrays: `value` and `std_dev` with one entry per measured input in the
documented order, then `correlation`, `out`, `out_grad` and `detail`. Passing a NULL correlation means the inputs are
independent (the identity). A table is row-major n by n, symmetric, with a diagonal of 1 and positive semi-definite,
else status 8. `out_grad` is NULL or the full gradient, row-major, output by input (n entries for one output): the
derivative of the output with respect to each measured input, taken at the exact input value, and it needs no
std_dev. A zero std_dev for an input is an exact input and adds nothing to the output std_dev. The output memory
(`out` and `out_grad`) changes only when the call returns 0.

```c
double value[2] = {450.0, 800.0}, std_dev[2] = {0.5, 4.0};
double correlation[4] = {1.0, 0.3, 0.3, 1.0};  /* row-major; pass NULL for identity */
double grad[2];                                  /* d out / d t, d out / d rho */
rm_measured_out out;
rm_helmholtz_error_detail detail;
int32_t code = rm_helmholtz_water_viscosity_propagate(value, std_dev, correlation, &out, grad, &detail);
```

## Technical notes

`capi/` is a thin, stateless layer over the Rust crate: it has no formulas of
its own. Every successful numerical result has the bits of the corresponding
Rust result at the same precision. The layer allocates nothing; it copies terms
into fixed stack buffers of `RM_HELMHOLTZ_MAX_TERMS` (64) entries per array.
Caller arrays are read only and are not retained after the call.

with appropriate provenance. The example uses made-up
with appropriate provenance. The example uses made-up
test data and makes no claim about a real fluid.

The checked-in header is generated from `capi/src/lib.rs`. The gate checks that regeneration gives the same header.
Use that header for field layouts and prototypes rather than writing declarations yourself.
`rm_helmholtz_version()` returns a static NUL-terminated core version string.
Do not free it or the strings that `rm_helmholtz_error_kind_name` returns.

The C99 source is [capi/examples/example.c](https://github.com/ricemath/ricemath-helmholtz/blob/main/capi/examples/example.c).
Fluid 1 has no ideal power terms; the example supplies a dummy array with
length zero. The gate compiles both static and shared versions and compares
both outputs against this captured output:

<!-- expected output of capi/examples/example.c -->
```text
state p=870.334256345211 h=21059.9803454158 s=109.168492436946 cp=32.96513167837 w=212.019113823484
density vapor=68.78966837927
density liquid=9075.34158703136
saturation p=22852.1672067771 rho_l=10343.2762478571 rho_v=13.7585887648487 iterations=7
flash phase=1 rho=117.607518598431
virial_b=-0.000901791299623214
error code=769 kind=1 name=invalid_input position=2 field=rho reason=must be finite and greater than 0
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
