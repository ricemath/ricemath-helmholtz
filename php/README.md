# Helmholtz for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you calculate the properties of liquids and gases.
Supply your own fluid model. No data for real substances are included.
The package is `ricemath/helmholtz`, namespace `RiceMath\Helmholtz`.
It calls the C shared library of this project through the FFI extension of PHP.
It needs PHP 8.2 or newer (tested on 8.2 to 8.5), `ext-ffi`, and no other package.

## Install

Build and use the package from the source. Run these steps from the repository root:

```sh
cargo build --release -p ricemath-helmholtz-capi
```

Copy the `php/` folder into your project. In the `composer.json` of your project, add a path repository:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/helmholtz": "*@dev"}
}
```

Then run `composer update ricemath/helmholtz`. Without Composer, use `require 'php/src/autoload.php';`.

The package finds the C library in this order:

1. The environment variable `RICEMATH_HELMHOLTZ_LIB`: the full path of `libricemath_helmholtz_capi.so` (`.dylib` on macOS, `ricemath_helmholtz_capi.dll` on Windows).
2. The folder `php/lib/`.
3. The system library search.

When the library is not found, the exception names each place that was tried.

### Enable FFI

PHP starts FFI in the command line with the setting `ffi.enable=1`, for example `php -d ffi.enable=1 example.php`.
For a web server (PHP-FPM or Apache), the default `ffi.enable=preload` allows FFI only in a preloaded script, not in a request.
Use one of two ways: set `ffi.enable=1` in `php.ini` (only for a server that runs your own code), or
set `opcache.preload` to a script that loads the package, and keep `ffi.enable=preload`.
A preload script can call `require '/path/to/php/src/autoload.php';` and `RiceMath\Helmholtz\Library::ffi();`.

## Example

The coefficients describe a made-up model. Save this complete program as `example.php`.
The first line of the program takes the autoload file from the variable `RICEMATH_HELMHOLTZ_AUTOLOAD`, or uses `vendor/autoload.php`.

```php
<?php

declare(strict_types=1);

require getenv('RICEMATH_HELMHOLTZ_AUTOLOAD') ?: 'vendor/autoload.php';

use RiceMath\Helmholtz\Helmholtz;
use RiceMath\Helmholtz\HelmholtzException;

$ideal = ['a1' => 0.0, 'a2' => 0.0, 'c' => 1.0, 'power' => [], 'planck' => []];
echo 'reduced energy = ', Helmholtz::alpha0($ideal, 1.0, 1.0)->a, "\n";
try {
    Helmholtz::alpha0($ideal, 0.0, 1.0);
} catch (HelmholtzException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

```text
reduced energy = 0
InvalidInput: delta
```

Input records are PHP arrays with the field names of the C structures (for example `t_red`, `rho_red`).
A list of terms is a list of arrays. Counts are found from the lists. Results are `readonly` objects with camelCase properties (`aD`, `rhoL`).

## How to read an error

A rejected call throws one exception, `RiceMath\Helmholtz\HelmholtzException`. It has these fields:

- `kind`: the enum `ErrorKind` (`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable`, `LibraryNotFound`).
- `field`: the input that the C library names; `reason`: the text of the reason; `position`: the zero-based position of the input in the C call, or -1.
- `set`: the mask of the detail that is set (1 expected count, 2 found count, 4 index, 8 expected number, 16 found number). Read `expected`, `found`, `index`, `expectedValue` and `foundValue` only when their bit is set.

## Numbers with a standard deviation

A method that ends in `U` takes `Measured` inputs (a value and a standard deviation) and returns an `Uncertain` result.
The result has `value`, `stdDev` and `note`. A `note` of 0 means nothing to report. Other notes: 1 near a limit, 2 not available (the value and the standard deviation are NaN).
`Helmholtz::noteText($note)` gives the text of a note.
A method that ends in `Propagate` takes lists of values and standard deviations, and a correlation table or `null`.
It also gives the `gradient` of the result for each input. The `F32` forms use `float` precision in the C library.

```php
<?php

declare(strict_types=1);

require getenv('RICEMATH_HELMHOLTZ_AUTOLOAD') ?: 'vendor/autoload.php';

use RiceMath\Helmholtz\Helmholtz;
use RiceMath\Helmholtz\Measured;

$plain = Helmholtz::sublimationPressure(230.0);
$measured = Helmholtz::sublimationPressureU(new Measured(230.0, 0.5));
printf("plain = %.12g Pa\n", $plain);
printf("measured = %.12g Pa +- %.6g Pa\n", $measured->value, $measured->stdDev);
echo 'same value = ', $plain === $measured->value ? 'true' : 'false', "\n";
```

```text
plain = 8.94735274019 Pa
measured = 8.94735274019 Pa +- 0.520128 Pa
same value = true
```

## Functions

Methods are static on `RiceMath\Helmholtz\Helmholtz`, with lowerCamelCase names.
For each C function with `_f32`, the method ends in `F32` and uses `float` precision. For each `_u` function the method ends in `U` (`UF32` for float).
Units are molar SI: K, mol/m^3, Pa, J/mol, J/(mol K), kg/mol, m/s. Reduced inputs and energy derivatives have no unit.
Water calls use kg/m^3 for density. Phase 0 is liquid, 1 vapor and 2 stable; flash phase 2 means supercritical.
`Helmholtz::errorKind($code)`, `errorKindName($code)`, `version()` and `noteText($note)` give the fixed interface of the C library.
This library has no `bulk` and no `batch` call now; a call of this kind would have its own line in the table.

<!-- php-functions:begin (generated by tools/gen_php.py) -->
| PHP methods | Inputs (unit) | Result (unit) |
| --- | --- | --- |
| `alpha0`, `alpha0F32` | `ideal` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `alphar`, `alpharF32` | `residual` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `powerTerms`, `powerTermsF32` | `terms` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `gaussTerms`, `gaussTermsF32` | `terms` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `nonanalyticTerms`, `nonanalyticTermsF32` | `terms` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `errorKind` | `code` (1) | text or number |
| `errorKindName` | `code` (1) | text or number |
| `version` | none | text or number |
| `ancillaryPressure`, `ancillaryPressureF32`, `ancillaryPressurePropagate`, `ancillaryPressurePropagateF32`, `ancillaryPressureU`, `ancillaryPressureUF32` | `terms` (1), `tCrit` (K), `pCrit` (Pa), `t` (K) | number (unit: Pa) |
| `ancillaryLiquidDensity`, `ancillaryLiquidDensityF32`, `ancillaryLiquidDensityPropagate`, `ancillaryLiquidDensityPropagateF32`, `ancillaryLiquidDensityU`, `ancillaryLiquidDensityUF32` | `terms` (1), `tCrit` (K), `rhoCrit` (mol/m^3), `t` (K) | number (unit: mol/m^3) |
| `ancillaryVaporDensity`, `ancillaryVaporDensityF32`, `ancillaryVaporDensityPropagate`, `ancillaryVaporDensityPropagateF32`, `ancillaryVaporDensityU`, `ancillaryVaporDensityUF32` | `terms` (1), `tCrit` (K), `rhoCrit` (mol/m^3), `t` (K) | number (unit: mol/m^3) |
| `state`, `stateF32` | `fluid` (1), `t` (K), `rho` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `densityPt`, `densityPtF32` | `fluid` (1), `p` (Pa), `t` (K), `phase` (code 0, 1 or 2) | number (unit: mol/m^3) |
| `flashPt`, `flashPtF32` | `fluid` (1), `p` (Pa), `t` (K) | record (unit: see the record fields; reduced values: 1) |
| `saturationT`, `saturationTF32` | `fluid` (1), `t` (K), `rhoL0` (mol/m^3), `vaporStart` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `saturationP`, `saturationPF32` | `fluid` (1), `p` (Pa), `t0` (K), `rhoL0` (mol/m^3), `vaporStart` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `virialB`, `virialBF32` | `fluid` (1), `t` (K) | number (unit: see the record fields; reduced values: 1) |
| `virialC`, `virialCF32` | `fluid` (1), `t` (K) | number (unit: see the record fields; reduced values: 1) |
| `boyleTemperature`, `boyleTemperatureF32` | `fluid` (1), `tLo` (1), `tHi` (1) | number (unit: K) |
| `waterViscosity`, `waterViscosityF32`, `waterViscosityPropagate`, `waterViscosityPropagateF32`, `waterViscosityU`, `waterViscosityUF32` | `t` (K), `rho` (mol/m^3) | number (unit: Pa s) |
| `waterViscosityEnhanced`, `waterViscosityEnhancedF32`, `waterViscosityEnhancedPropagate`, `waterViscosityEnhancedPropagateF32`, `waterViscosityEnhancedU`, `waterViscosityEnhancedUF32` | `t` (K), `rho` (mol/m^3), `drhoDp` (kg/(m^3 Pa)), `drhoDpRef` (kg/(m^3 Pa)) | number (unit: Pa s) |
| `waterConductivity`, `waterConductivityF32`, `waterConductivityPropagate`, `waterConductivityPropagateF32`, `waterConductivityU`, `waterConductivityUF32` | `t` (K), `rho` (mol/m^3) | number (unit: W/(m K)) |
| `waterConductivityEnhanced`, `waterConductivityEnhancedF32`, `waterConductivityEnhancedPropagate`, `waterConductivityEnhancedPropagateF32`, `waterConductivityEnhancedU`, `waterConductivityEnhancedUF32` | `t` (K), `rho` (mol/m^3), `critical` (1) | number (unit: W/(m K)) |
| `meltingPressure`, `meltingPressureF32`, `meltingPressurePropagate`, `meltingPressurePropagateF32`, `meltingPressureU`, `meltingPressureUF32` | `ice` (code 0 to 4), `t` (K) | number (unit: Pa) |
| `meltingRange`, `meltingRangeF32` | `ice` (code 0 to 4) | record (unit: see the record fields; reduced values: 1) |
| `sublimationPressure`, `sublimationPressureF32`, `sublimationPressurePropagate`, `sublimationPressurePropagateF32`, `sublimationPressureU`, `sublimationPressureUF32` | `t` (K) | number (unit: Pa) |
| `surfaceTension`, `surfaceTensionF32`, `surfaceTensionPropagate`, `surfaceTensionPropagateF32`, `surfaceTensionU`, `surfaceTensionUF32` | `terms` (1), `tCrit` (K), `t` (K) | number (unit: N/m) |
| `surfaceTensionDt`, `surfaceTensionDtF32`, `surfaceTensionDtPropagate`, `surfaceTensionDtPropagateF32`, `surfaceTensionDtU`, `surfaceTensionDtUF32` | `terms` (1), `tCrit` (K), `t` (K) | number (unit: N/m) |
| `ancillaryPressureDt`, `ancillaryPressureDtF32`, `ancillaryPressureDtPropagate`, `ancillaryPressureDtPropagateF32`, `ancillaryPressureDtU`, `ancillaryPressureDtUF32` | `terms` (1), `tCrit` (K), `pCrit` (Pa), `t` (K) | number (unit: Pa) |
| `ancillaryLiquidDensityDt`, `ancillaryLiquidDensityDtF32`, `ancillaryLiquidDensityDtPropagate`, `ancillaryLiquidDensityDtPropagateF32`, `ancillaryLiquidDensityDtU`, `ancillaryLiquidDensityDtUF32` | `terms` (1), `tCrit` (K), `rhoCrit` (mol/m^3), `t` (K) | number (unit: mol/m^3) |
| `ancillaryVaporDensityDt`, `ancillaryVaporDensityDtF32`, `ancillaryVaporDensityDtPropagate`, `ancillaryVaporDensityDtPropagateF32`, `ancillaryVaporDensityDtU`, `ancillaryVaporDensityDtUF32` | `terms` (1), `tCrit` (K), `rhoCrit` (mol/m^3), `t` (K) | number (unit: mol/m^3) |
| `ancillaryTemperature`, `ancillaryTemperatureF32` | `terms` (1), `tCrit` (K), `pCrit` (Pa), `tMin` (K), `p` (Pa) | number (unit: K) |
| `sinhCoshTerms`, `sinhCoshTermsF32` | `sinh` (1), `cosh` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `doubleExpTerms`, `doubleExpTermsF32` | `terms` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `spinodalDensities`, `spinodalDensitiesF32` | `fluid` (1), `t` (K) | record (unit: see the record fields; reduced values: 1) |
| `saturationPFromAncillary`, `saturationPFromAncillaryF32` | `fluid` (1), `pressure` (1), `liquid` (1), `vapor` (1), `tMin` (K), `p` (Pa) | record (unit: see the record fields; reduced values: 1) |
| `criticalPoint`, `criticalPointF32` | `fluid` (1), `t0` (K), `rho0` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `saturationTFromAncillary`, `saturationTFromAncillaryF32` | `fluid` (1), `liquid` (1), `vapor` (1), `t` (K) | record (unit: see the record fields; reduced values: 1) |
| `saturationTFromSpinodal`, `saturationTFromSpinodalF32` | `fluid` (1), `t` (K) | record (unit: see the record fields; reduced values: 1) |
| `stateDerived`, `stateDerivedF32` | `fluid` (1), `t` (K), `rho` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `vaporization`, `vaporizationF32` | `fluid` (1), `t` (K), `rhoL0` (mol/m^3), `rhoV0` (1) | record (unit: see the record fields; reduced values: 1) |
| `saturationSlopes`, `saturationSlopesF32` | `fluid` (1), `t` (K), `liquid0` (1), `vapor0` (1) | record (unit: see the record fields; reduced values: 1) |
| `flashPh`, `flashPhF32` | `fluid` (1), `p` (Pa), `h` (J/mol), `tLo` (1), `tHi` (1) | record (unit: see the record fields; reduced values: 1) |
| `flashPs`, `flashPsF32` | `fluid` (1), `p` (Pa), `s` (J/(mol K)), `tLo` (1), `tHi` (1) | record (unit: see the record fields; reduced values: 1) |
| `flashTq`, `flashTqF32` | `fluid` (1), `t` (K), `quality` (1), `rhoL0` (mol/m^3), `vaporStart` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `flashPq`, `flashPqF32` | `fluid` (1), `p` (Pa), `quality` (1), `t0` (K), `rhoL0` (mol/m^3), `vaporStart` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `flashTrho`, `flashTrhoF32` | `fluid` (1), `t` (K), `rho` (mol/m^3), `rhoL0` (mol/m^3), `vaporStart` (mol/m^3) | record (unit: see the record fields; reduced values: 1) |
| `virialBDt`, `virialBDtF32` | `fluid` (1), `t` (K) | number (unit: see the record fields; reduced values: 1) |
| `jouleThomsonZeroDensity`, `jouleThomsonZeroDensityF32` | `fluid` (1), `t` (K) | number (unit: mol/m^3) |
| `jouleThomsonInversionZeroDensity`, `jouleThomsonInversionZeroDensityF32` | `fluid` (1), `tLo` (1), `tHi` (1) | number (unit: mol/m^3) |
| `reducingGerg`, `reducingGergF32` | `x` (mol/mol), `pure` (1), `pairs` (1) | record (unit: see the record fields; reduced values: 1) |
| `reducingLj`, `reducingLjF32` | `x` (mol/mol), `pure` (1), `pairs` (1) | record (unit: see the record fields; reduced values: 1) |
| `mixtureAlpha`, `mixtureAlphaF32` | `x` (mol/mol), `components` (1), `reducing` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `departure`, `departureF32` | `x` (mol/mol), `pairs` (1), `delta` (1), `tau` (1) | record (unit: see the record fields; reduced values: 1) |
| `mixtureAlphaDeparture`, `mixtureAlphaDepartureF32` | `x` (mol/mol), `components` (1), `reducing` (1), `delta` (1), `tau` (1), `pairs` (1) | record (unit: see the record fields; reduced values: 1) |
| `noteText` | `note` (1) | text or number |
<!-- php-functions:end -->

<!-- php-sections:begin -->
Not in this language: Derivs::plus, Derivs::to_array, Derivs::zero, Float::abs, Float::exp, Float::exp_m1, Float::from_f64, Float::from_u32, Float::is_finite, Float::ln, Float::ln_1p, Float::mul_add, Float::powf, Float::powi, Float::sqrt, Float::to_f64, Fluid::check, Ideal::check, Measured::exact, Measured::new, Measured::std_dev, Measured::value, Residual::check, State::to_array, StateDerived::to_array, WaterConductivityCriticalU::new_u, ancillary_liquid_density_batch, ancillary_temperature_u, batch_kernel, check_correlation, density_pt_u, gerg_terms, joule_thomson_zero_density_u, propagate, surface_tension_batch, virial_b_u, virial_c_u

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

### powerTerms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

### gaussTerms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

### nonanalyticTerms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

### ancillaryPressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

### ancillaryLiquidDensity

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

### ancillaryVaporDensity

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

### densityPt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

### flashPt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

### saturationT

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

### saturationP

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

### virialB

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

### virialC

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

### boyleTemperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

### waterViscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

### waterViscosityEnhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

### waterConductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

### waterConductivityEnhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

### meltingPressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

### meltingRange

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

### sublimationPressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

### surfaceTension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

### surfaceTensionDt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

### ancillaryPressureDt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

### ancillaryLiquidDensityDt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

### ancillaryVaporDensityDt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

### ancillaryTemperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

### sinhCoshTerms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

### doubleExpTerms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

### spinodalDensities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

### saturationPFromAncillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

### criticalPoint

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

### saturationTFromAncillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

### saturationTFromSpinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

### stateDerived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

### saturationSlopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

### flashPh

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

### flashPs

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

### flashTq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

### flashPq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

### flashTrho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

### virialBDt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

### jouleThomsonZeroDensity

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

### jouleThomsonInversionZeroDensity

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

### reducingGerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

### reducingLj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

### mixtureAlpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

### mixtureAlphaDeparture

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

### ancillaryPressurePropagate

**In plain words:** Finds the saturation pressure in Pa and its full gradient from arrays of value and standard deviation of the temperature.

### ancillaryPressureDtPropagate

**In plain words:** Finds the slope of the saturation pressure in Pa/K and its full gradient from arrays of value and standard deviation of the temperature.

### ancillaryLiquidDensityPropagate

**In plain words:** Finds the saturated liquid density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

### ancillaryLiquidDensityDtPropagate

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

### ancillaryVaporDensityPropagate

**In plain words:** Finds the saturated vapor density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

### ancillaryVaporDensityDtPropagate

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

### surfaceTensionPropagate

**In plain words:** Finds the surface tension in N/m and its full gradient from arrays of value and standard deviation of the temperature.

### surfaceTensionDtPropagate

**In plain words:** Finds the slope of the surface tension in N/(m K) and its full gradient from arrays of value and standard deviation of the temperature.

### waterViscosityPropagate

**In plain words:** Finds the dynamic viscosity in Pa s and its full gradient from arrays of value and standard deviation of t, rho.

### waterViscosityEnhancedPropagate

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s and its full gradient from arrays of value and standard deviation of t, rho, drho_dp, drho_dp_ref.

### waterConductivityPropagate

**In plain words:** Finds the thermal conductivity in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho.

### waterConductivityEnhancedPropagate

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref.

### sublimationPressurePropagate

**In plain words:** Finds the sublimation pressure in Pa and its full gradient from arrays of value and standard deviation of t.

### meltingPressurePropagate

**In plain words:** Finds the melting pressure in Pa and its full gradient from arrays of value and standard deviation of ice, t.

### ancillaryPressureU

**In plain words:** Finds the saturation pressure in Pa when the temperature is a measured number with a standard deviation.

### ancillaryPressureDtU

**In plain words:** Finds the slope of the saturation pressure in Pa/K when the temperature is a measured number with a standard deviation.

### ancillaryLiquidDensityU

**In plain words:** Finds the saturated liquid density in mol/m^3 when the temperature is a measured number with a standard deviation.

### ancillaryLiquidDensityDtU

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) when the temperature is a measured number with a standard deviation.

### ancillaryVaporDensityU

**In plain words:** Finds the saturated vapor density in mol/m^3 when the temperature is a measured number with a standard deviation.

### ancillaryVaporDensityDtU

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) when the temperature is a measured number with a standard deviation.

### surfaceTensionU

**In plain words:** Finds the surface tension in N/m when the temperature is a measured number with a standard deviation.

### surfaceTensionDtU

**In plain words:** Finds the slope of the surface tension in N/(m K) when the temperature is a measured number with a standard deviation.

### waterViscosityU

**In plain words:** Finds the dynamic viscosity in Pa s when the inputs are measured numbers with a standard deviation.

### waterViscosityEnhancedU

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s when the inputs are measured numbers with a standard deviation.

### waterConductivityU

**In plain words:** Finds the thermal conductivity in W/(m K) when the inputs are measured numbers with a standard deviation.

### waterConductivityEnhancedU

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) when the inputs are measured numbers with a standard deviation.

### sublimationPressureU

**In plain words:** Finds the sublimation pressure in Pa when the inputs are measured numbers with a standard deviation.

### meltingPressureU

**In plain words:** Finds the melting pressure in Pa when the inputs are measured numbers with a standard deviation.

### ancillaryPressureUF32

**In plain words:** Finds the saturation pressure in Pa when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### ancillaryPressureDtUF32

**In plain words:** Finds the slope of the saturation pressure in Pa/K when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### ancillaryLiquidDensityUF32

**In plain words:** Finds the saturated liquid density in mol/m^3 when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### ancillaryLiquidDensityDtUF32

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### ancillaryVaporDensityUF32

**In plain words:** Finds the saturated vapor density in mol/m^3 when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### ancillaryVaporDensityDtUF32

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### surfaceTensionUF32

**In plain words:** Finds the surface tension in N/m when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### surfaceTensionDtUF32

**In plain words:** Finds the slope of the surface tension in N/(m K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

### waterViscosityUF32

**In plain words:** Finds the dynamic viscosity in Pa s when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

### waterViscosityEnhancedUF32

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

### waterConductivityUF32

**In plain words:** Finds the thermal conductivity in W/(m K) when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

### waterConductivityEnhancedUF32

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

### sublimationPressureUF32

**In plain words:** Finds the sublimation pressure in Pa when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

### meltingPressureUF32

**In plain words:** Finds the melting pressure in Pa when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.
<!-- php-sections:end -->

## Release notes

No release yet. The package is not on Packagist.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
