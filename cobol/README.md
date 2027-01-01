# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

The COBOL copybooks and the C library let GnuCOBOL programs calculate the properties of ordinary water (viscosity, thermal conductivity, ice melting pressure and range, sublimation pressure) and of a fluid from your own model.
Every call returns a status: 0 is success, any other value is an error code.
On an error the output is not changed.

## Install

Build the C library with `cargo build --release -p ricemath-helmholtz-capi`.
You need GnuCOBOL 3 or later (`cobc`). The copybooks are in `cobol/copybooks/`.
Compile with `cobc -x -free -fstatic-call -I cobol/copybooks program.cob -L target/release -lricemath_helmholtz_capi`.
Run with `LD_LIBRARY_PATH=target/release COB_PRELOAD=target/release/libricemath_helmholtz_capi.so ./program`.

## Example

This program, `cobol/examples/water_example.cob`, finds the viscosity of water at 298.15 K and 998 kg/m³.
Then it calls the same function with a temperature of -5 K, which is not valid.

```cobol
CALL "rm_helmholtz_water_viscosity" USING
    BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE MU
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
```

Output:

```text
status      0  viscosity in Pa s 0.000889735100149
status    257
```

## Errors

A status of 0 means success.
Any other status is the kind plus 256 times the place of the input, counting from 1.
The kind is 1 for an input that is not valid, 2 for no value, 3 for no convergence and 4 for a null pointer.
In the example, 257 is kind 1 at input 1 (the temperature).
`RM-HELMHOLTZ-ERROR-DETAIL-FIELD` and `RM-HELMHOLTZ-ERROR-DETAIL-REASON` name the field and the reason.

Call the C library from GnuCOBOL 3 or later. The copybooks in `cobol/copybooks/` give the record
layouts and the constants; they are made by `tools/cobol/gen_copybooks.py`.

## Plain usage

Pass the arrays by reference and the numbers by value. The function returns a status; 0 is success.

```cobol
CALL "rm_helmholtz_ancillary_pressure" USING
    BY REFERENCE TERMS BY VALUE 3
    BY VALUE CRIT-T BY VALUE CRIT-P BY VALUE T-IN
    BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
    RETURNING PLAIN-RC
```

Build with `cobc -x -free -fstatic-call -I cobol/copybooks program.cob -lricemath_helmholtz_capi`.

## Optional uncertainty

Add `COPY "rmuncert.cpy".` and call the `_propagate` form of the same function. Each input is a
measured value and a standard deviation, in the plain argument order; the arrays go by reference.
Both calls side by side:

```cobol
*> plain
CALL "rm_helmholtz_ancillary_pressure" USING
    BY REFERENCE TERMS BY VALUE 3 BY VALUE CRIT-T BY VALUE CRIT-P
    BY VALUE T-IN BY REFERENCE PLAIN-VALUE
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING PLAIN-RC
*> with uncertainty
CALL "rm_helmholtz_ancillary_pressure_propagate" USING
    BY REFERENCE TERMS BY VALUE 3 BY VALUE CRIT-T BY VALUE CRIT-P
    BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
    BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
```

`CORR-PTR` is a null pointer (inputs independent) or the address of a row-major correlation
table. `GRAD` receives one gradient entry for each measured input. An input with a standard
deviation of 0 is exact. A negative, infinite or NaN deviation gives status 263 and the field
`std_dev`.

Read the note after a status of 0: `RM-MEASURED-OUT-NOTE` is 0, or a kind (1 near_limit, 2
unavailable) plus 256 times the input position. `rm_helmholtz_note_text` returns its static text.
See `cobol/examples/uncertain.cob`, which runs all eight ancillary functions and reads the notes.

The eight ancillary forms are `ancillary_pressure`, `ancillary_pressure_dt`,
`ancillary_liquid_density`, `ancillary_liquid_density_dt`, `ancillary_vapor_density`,
`ancillary_vapor_density_dt`, `surface_tension` and `surface_tension_dt`.

### Uncertainty of the water functions

Each water function has a `_propagate` form too. The inputs are `VAL-LIST` (a `COMP-2` table) and
`SD-LIST` (the standard deviations), in the order of the plain arguments; the exact `ice` code
stays a plain `BY VALUE` argument. A plain call and a call with uncertainty of the sublimation
pressure at 230 K, with a standard deviation of 0.5 K:

```cobol
*> plain
CALL "rm_helmholtz_sublimation_pressure" USING
    BY VALUE T-IN BY REFERENCE PLAIN-VALUE
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING PLAIN-RC
*> with uncertainty: V-ITEM(1) is 230.0, S-ITEM(1) is 0.5
CALL "rm_helmholtz_sublimation_pressure_propagate" USING
    BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
    BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
```

The value is the plain value, to the last bit. A correlation table has one row for each input
(2 x 2 for `t` and `rho`). Inputs of each form:

| Function | `_propagate` inputs in order |
|---|---|
| `water_viscosity` | `t`, `rho` |
| `water_viscosity_enhanced` | `t`, `rho`, `drho_dp`, `drho_dp_ref` |
| `water_conductivity` | `t`, `rho` |
| `water_conductivity_enhanced` | `t`, `rho`, `cp`, `cv`, `viscosity`, `drho_dp`, `drho_dp_ref` |
| `sublimation_pressure` | `t` |
| `melting_pressure` | `t` (the `ice` code first, by value) |

`cobol/examples/uncertain_water.cob` runs all six, with exact, correlated, near-limit and
out-of-range cases, and the test `tests/cobol_uncertain_water.rs` checks it.
Near a limit the note is `near_limit` (kind 1) with the input position; a jump of the formula
gives the status for `unavailable`.

Plain calls do not change: their signatures, types, errors and results are the same.

## Library version

### version

**In plain words:** Gives the version text of the linked C library.

**Call:** `CALL "rm_helmholtz_version" RETURNING VERSION-PTR`, with
`VERSION-PTR USAGE POINTER`. Set the address of a `BASED PIC X` field to
that pointer and read through the first low-value byte (the C string terminator).
The pointer refers to library-owned storage; do not free or change it.

**Inputs:** None. There is no error-detail argument.

**Result:** A pointer to the zero-terminated version text. This function returns
no status code. See `cobol/tests/replay.cob`, paragraph `CHECK-VERSION`.

## Water

All numbers are `COMP-2`. Reference data of the tests: `tests/data/water_*.tsv`.

### water_viscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Call:** `CALL "rm_helmholtz_water_viscosity"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `t` in K, above 0; `rho` in kg/m³, 0 or more. All finite. Check pressure and phase yourself.

**Result:** `out`: viscosity in Pa s.

**It fails when:** `t` or `rho` is not valid (kind 1).

### water_viscosity_enhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Call:** `CALL "rm_helmholtz_water_viscosity_enhanced"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `t` in K; `rho` in kg/m³; `drho_dp` and `drho_dp_ref` in kg/(m³ Pa), 0 or more, at `t` and at 970.644 K for the same density.

**Result:** `out`: viscosity in Pa s.

**It fails when:** An input is not valid (kind 1) or the result is not positive (kind 2).

### water_conductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Call:** `CALL "rm_helmholtz_water_conductivity"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `t` in K, above 0; `rho` in kg/m³, 0 or more.

**Result:** `out`: thermal conductivity in W/(m K).

**It fails when:** `t` or `rho` is not valid (kind 1).

### water_conductivity_enhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Call:** `CALL "rm_helmholtz_water_conductivity_enhanced"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `t` in K; `rho` in kg/m³; `critical` is an `RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL` record with `cp` and `cv` in J/(kg K) (`cp` at least `cv`, both above 0), `viscosity` in Pa s and `drho_dp`, `drho_dp_ref` in kg/(m³ Pa).

**Result:** `out`: thermal conductivity in W/(m K).

**It fails when:** An input is not valid (kind 1) or the result is not positive (kind 2).

### melting_pressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Call:** `CALL "rm_helmholtz_melting_pressure"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `ice`: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII (`BINARY-LONG`, by value); `t` in K, inside the range of `melting_range`.

**Result:** `out`: melting pressure in Pa.

**It fails when:** `ice` or `t` is not valid (kind 1).

### melting_range

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Call:** `CALL "rm_helmholtz_melting_range"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `ice` as above.

**Result:** `out` is a record `RM-HELMHOLTZ-MELTING-RANGE-VALUES` with `RM-HELMHOLTZ-MELTING-RANGE-VALUES-LO` and `-HI`, the lowest and highest temperature in K.

**It fails when:** `ice` is not 0 to 4 (kind 1).

### sublimation_pressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Call:** `CALL "rm_helmholtz_sublimation_pressure"`; the status is the returned value (`RETURNING`), the result goes in the output field.

**Inputs:** `t` in K, from 50 K to 273.16 K.

**Result:** `out`: sublimation pressure in Pa.

**It fails when:** `t` is not valid (kind 1).


Not in this language: alpha0, alphar, ancillary_liquid_density, ancillary_liquid_density_batch, ancillary_liquid_density_dt, ancillary_liquid_density_dt_propagate, ancillary_liquid_density_dt_u, ancillary_liquid_density_dt_u_f32, ancillary_liquid_density_propagate, ancillary_liquid_density_u, ancillary_liquid_density_u_f32, ancillary_pressure, ancillary_pressure_dt, ancillary_pressure_dt_propagate, ancillary_pressure_dt_u, ancillary_pressure_dt_u_f32, ancillary_pressure_propagate, ancillary_pressure_u, ancillary_pressure_u_f32, ancillary_temperature, ancillary_vapor_density, ancillary_vapor_density_dt, ancillary_vapor_density_dt_propagate, ancillary_vapor_density_dt_u, ancillary_vapor_density_dt_u_f32, ancillary_vapor_density_propagate, ancillary_vapor_density_u, ancillary_vapor_density_u_f32, batch_kernel, boyle_temperature, check_correlation, critical_point, density_pt, departure, Derivs::plus, Derivs::to_array, Derivs::zero, double_exp_terms, flash_ph, flash_pq, flash_ps, flash_pt, flash_tq, flash_trho, Float::abs, Float::exp, Float::exp_m1, Float::from_f64, Float::from_u32, Float::is_finite, Float::ln, Float::ln_1p, Float::mul_add, Float::powf, Float::powi, Float::sqrt, Float::to_f64, Fluid::check, gauss_terms, gerg_terms, Ideal::check, joule_thomson_inversion_zero_density, joule_thomson_zero_density, Measured::exact, Measured::new, Measured::std_dev, Measured::value, melting_pressure_propagate, melting_pressure_u, melting_pressure_u_f32, mixture_alpha, mixture_alpha_departure, nonanalytic_terms, power_terms, propagate, Residual::check, saturation_p, saturation_p_from_ancillary, saturation_slopes, saturation_t, saturation_t_from_ancillary, saturation_t_from_spinodal, sinh_cosh_terms, spinodal_densities, state, State::to_array, state_derived, StateDerived::to_array, sublimation_pressure_propagate, sublimation_pressure_u, sublimation_pressure_u_f32, surface_tension, surface_tension_batch, surface_tension_dt, surface_tension_dt_propagate, surface_tension_dt_u, surface_tension_dt_u_f32, surface_tension_propagate, surface_tension_u, surface_tension_u_f32, vaporization, virial_b, virial_b_dt, virial_c, WaterConductivityCriticalU::new_u, water_conductivity_enhanced_propagate, water_conductivity_enhanced_u, water_conductivity_enhanced_u_f32, water_conductivity_propagate, water_conductivity_u, water_conductivity_u_f32, water_viscosity_enhanced_propagate, water_viscosity_enhanced_u, water_viscosity_enhanced_u_f32, water_viscosity_propagate, water_viscosity_u, water_viscosity_u_f32

These functions have no COBOL call yet, or are Rust-only helpers. Use the C call of the same name from `docs/c-api.md`.

### reducing_gerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Call:** `CALL "rm_helmholtz_reducing_gerg"`; the status is the returned value (`RETURNING`), the results go in the output fields. See `cobol/tests/mixture.cob` for a complete call.

**Inputs:** the mole fractions `x` (they add up to 1); a table of `RM-HELMHOLTZ-PURE-CRITICAL` (`t_c` in K, `rho_c` in mol/m³) for each component and its count `n`; a table of n(n-1)/2 `RM-HELMHOLTZ-GERG-PAIR` and its count.

**Result:** `out` is `RM-HELMHOLTZ-REDUCING` with `t_r` in K and `rho_r` in mol/m³. The two derivative tables `dt_dx` and `drho_dx` get one value for each component.

**It fails when:** the fractions do not add up to 1, or a size is wrong (kind 1). The outputs stay unchanged.

### reducing_lj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Call:** `CALL "rm_helmholtz_reducing_lj"`, with the arguments of `reducing_gerg`; the pair table holds `RM-HELMHOLTZ-LJ-PAIR` (`zeta_t`, `zeta_v`).

**It fails when:** as for `reducing_gerg`.

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

This page adds the water viscosity, water conductivity, melting pressure, melting range and sublimation pressure calls.

## Technical notes

The tests of this folder now run in the gate. The reference data of the tests is run by `cobol/tests/run.sh` in the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
