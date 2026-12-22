# ricemath-helmholtz, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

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

The gate checks that regeneration produces the same header. Use that header for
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

| Target | Host | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux x86-64 (Ubuntu 24.04, glibc) | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux ARM64 (Ubuntu 24.04, glibc) | `.tar.gz` |
| `x86_64-apple-darwin` | macOS x86-64 | `.tar.gz` |
| `aarch64-apple-darwin` | macOS ARM64 | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows x86-64 (MSVC) | `.zip` |

Each archive has one folder with the same name as the archive, without its extension.
The folder contains `include/ricemath_helmholtz.h`, `lib/`, `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Unix archives contain a shared library and a static library.
Windows archives contain the DLL and its `.dll.lib` import library.
They also contain the static `.lib` library when the build produces it.
Use the import library to link to the DLL.
Keep the DLL in a directory on the program's library search path.

Download `SHA256SUMS.txt` and all five archives from the same release into one directory.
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
| [`virial_c`
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 116463 bytes)
