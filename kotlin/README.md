# Helmholtz for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you calculate the properties of liquids and gases.
Supply your own fluid model. No data for real substances are included.
The package is `com.ricemath.helmholtz.kotlin`. It is a thin layer over the Java package `com.ricemath.helmholtz`.
It adds named and default arguments and result fields with names. It does no calculation and makes no native call of its own.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build it from the source. Run these steps from the repository root. You need `cargo`, `javac` (JDK 22 or later) and `kotlinc`.

```sh
cargo build --release -p ricemath-helmholtz-capi
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/helmholtz/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/helmholtz/kotlin/*.kt
```

Add `target/kotlin/java`, `target/kotlin/classes` and the file `kotlin-stdlib.jar` of your Kotlin compiler to the class path.
Give the path of the C library with `-Dricemath.helmholtz.lib=/absolute/path/to/libricemath_helmholtz_capi.so`.
Start the JVM with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.kt`. The coefficients describe a made-up model.

```kotlin
import com.ricemath.helmholtz.kotlin.HelmholtzException
import com.ricemath.helmholtz.kotlin.Ideal
import com.ricemath.helmholtz.kotlin.IdealPower
import com.ricemath.helmholtz.kotlin.PlanckEinstein
import com.ricemath.helmholtz.kotlin.alpha0

fun main() {
    val ideal = Ideal(0.0, 0.0, 1.0, emptyArray<IdealPower>(), emptyArray<PlanckEinstein>())
    println("reduced energy = ${alpha0(ideal, delta = 1.0, tau = 1.0).a}")
    try {
        alpha0(ideal, delta = 0.0, tau = 1.0)
    } catch (error: HelmholtzException) {
        println("${error.kind()}: ${error.field()}")
    }
}
```

```text
reduced energy = 0.0
INVALID_INPUT: delta
```

## Errors

A rejected call throws `HelmholtzException`. Read `kind()` (for example `INVALID_INPUT` or `NO_VALUE`), `field()` (the name of the wrong input), `position()` and `reason()`.
`set()` tells which of `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` have a value: 1 expected count, 2 found count, 4 index, 8 expected scalar, 16 found scalar.
A call with a wrong array shape throws `IllegalArgumentException` and does not change the output arrays.

## Results with a standard deviation

Some functions take `Measured` inputs (a value and its standard deviation) and return an `Uncertain` result.
Use `measured(value, stdDev)`; `stdDev` is 0.0 when you leave it out.
Read `value()` and `stdDev()`. `gradient()` is the slope for each input. `warnings()` lists notes, for example `near_limit`, with the name of the input.
When a result is not available, `value()` throws `HelmholtzException` with the reason. Use `isAvailable()` to test first.
The `...Propagate` forms take arrays of values and standard deviations and an optional correlation matrix (`null` means no correlation).

```kotlin
UNCERTAIN_import com.ricemath.helmholtz.kotlin.HelmholtzException
import com.ricemath.helmholtz.kotlin.Ideal
import com.ricemath.helmholtz.kotlin.IdealPower
import com.ricemath.helmholtz.kotlin.PlanckEinstein
import com.ricemath.helmholtz.kotlin.alpha0

fun main() {
    val ideal = Ideal(0.0, 0.0, 1.0, emptyArray<IdealPower>(), emptyArray<PlanckEinstein>())
    println("reduced energy = ${alpha0(ideal, delta = 1.0, tau = 1.0).a}")
    try {
        alpha0(ideal, delta = 0.0, tau = 1.0)
    } catch (error: HelmholtzException) {
        println("${error.kind()}: ${error.field()}")
    }
}
```

```text
plain = 8.94735274019 Pa
measured = 8.94735274019 Pa +- 0.520128 Pa
same value = true
```

## Functions

Each function is a top-level function of the package. For every C `_f32` function use the `Float` form with the `F32` records.
Units are molar SI: K, mol/m³, Pa, J/mol, J/(mol K), kg/mol and m/s. Reduced inputs and energy derivatives have no unit.
A C function that the Java package does not have is listed with its reason in `kotlin/not-in-this-package.tsv`.

<!-- functions:begin -->

| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `alpha0` | `Double`, `Float` | `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `alphar` | `Double`, `Float` | `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `powerTerms` | `Double`, `Float` | `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `gaussTerms` | `Double`, `Float` | `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `nonanalyticTerms` | `Double`, `Float` | `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `errorKind` | `Double` | code | error category / |
| `errorKindName` | `Double` | code | category name / |
| `version` | `Double` |  | native library version / |
| `ancillaryPressure` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. | Pressure in Pa. This is a fitted estimate, not a phase-balance solve. An `Uncertain` result has the same unit as the plain result. |
| `ancillaryLiquidDensity` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. An `Uncertain` result has the same unit as the plain result. |
| `ancillaryVaporDensity` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. An `Uncertain` result has the same unit as the plain result. |
| `state` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). | A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units. |
| `densityPt` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units. | Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other. |
| `flashPt` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. | A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor. |
| `saturationT` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `saturationP` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `virialB` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Second virial coefficient in m³/mol; either sign is allowed. |
| `virialC` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Third virial coefficient in m⁶/mol²; either sign is allowed. |
| `boyleTemperature` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. | A root temperature in K within the bracket; the interval can contain more than one root. |
| `surfaceTension` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. | Surface tension in N/m; zero at the critical temperature. An `Uncertain` result has the same unit as the plain result. |
| `surfaceTensionDt` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. | Surface-tension slope in N/(m K). An `Uncertain` result has the same unit as the plain result. |
| `ancillaryPressureDt` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in Pa/K. An `Uncertain` result has the same unit as the plain result. |
| `ancillaryLiquidDensityDt` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in mol/(m³ K). An `Uncertain` result has the same unit as the plain result. |
| `ancillaryVaporDensityDt` | `Double`, `Float`, `Measured`, `Propagate` arrays | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in mol/(m³ K). An `Uncertain` result has the same unit as the plain result. |
| `ancillaryTemperature` | `Double`, `Float` | `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval. | Estimated temperature in K within `[t_min, t_crit]`. |
| `sinhCoshTerms` | `Double`, `Float` | `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros. |
| `doubleExpTerms` | `Double`, `Float` | `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `spinodalDensities` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`. |
| `saturationPFromAncillary` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts. | A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count. |
| `criticalPoint` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`. | The critical temperature in K, density in mol/m³, pressure in Pa and the step count. |
| `saturationTFromAncillary` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature. | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `saturationTFromSpinodal` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature. | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `stateDerived` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). | A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units. |
| `vaporization` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K. |
| `saturationSlopes` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence. | A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K). |
| `flashPh` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flashPs` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flashTq` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flashPq` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flashTrho` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature. | A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`. |
| `virialBDt` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Temperature derivative of the second virial coefficient in m³/(mol K). |
| `jouleThomsonZeroDensity` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Limiting Joule-Thomson coefficient in K/Pa. |
| `jouleThomsonInversionZeroDensity` | `Double`, `Float` | `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. | A root temperature in K within the bracket; the interval can contain more than one root. |
| `reducingGerg` | `Double`, `Float` | `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component. | A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction. |
| `reducingLj` | `Double`, `Float` | `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component. | A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction. |
| `mixtureAlpha` | `Double`, `Float` | `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component. | A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction. |
| `departure` | `Double`, `Float` | `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component. | A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction. |
| `mixtureAlphaDeparture` | `Double`, `Float` | The inputs of `mixture_alpha`, and `pairs` as for `departure`. | A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction. |
| `waterViscosity` | `Double`, `Float`, `Measured`, `Propagate` arrays | t, rho | Pa s An `Uncertain` result has the same unit as the plain result. |
| `waterViscosityEnhanced` | `Double`, `Float`, `Measured`, `Propagate` arrays | t, rho, drhoDp, drhoDpRef | Pa s An `Uncertain` result has the same unit as the plain result. |
| `waterConductivity` | `Double`, `Float`, `Measured`, `Propagate` arrays | t, rho | W/(m K) An `Uncertain` result has the same unit as the plain result. |
| `waterConductivityEnhanced` | `Double`, `Float`, `Measured`, `Propagate` arrays | t, rho, critical | W/(m K) An `Uncertain` result has the same unit as the plain result. |
| `meltingPressure` | `Double`, `Float`, `Measured`, `Propagate` arrays | ice, t | Pa An `Uncertain` result has the same unit as the plain result. |
| `meltingRange` | `Double`, `Float` | ice | K bounds |
| `sublimationPressure` | `Double`, `Float`, `Measured`, `Propagate` arrays | t | Pa An `Uncertain` result has the same unit as the plain result. |

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Kotlin:** `alpha0(ideal: Ideal, delta: Double, tau: Double): Derivs`; `alpha0(ideal: IdealF32, delta: Float, tau: Float): DerivsF32`

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.


### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Kotlin:** `alphar(residual: Residual, delta: Double, tau: Double): Derivs`; `alphar(residual: ResidualF32, delta: Float, tau: Float): DerivsF32`

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.


### powerTerms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Kotlin:** `powerTerms(terms: Array<PowerTerm>, delta: Double, tau: Double): Derivs`; `powerTerms(terms: Array<PowerTermF32>, delta: Float, tau: Float): DerivsF32`

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.


### gaussTerms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Kotlin:** `gaussTerms(terms: Array<GaussTerm>, delta: Double, tau: Double): Derivs`; `gaussTerms(terms: Array<GaussTermF32>, delta: Float, tau: Float): DerivsF32`

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.


### nonanalyticTerms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Kotlin:** `nonanalyticTerms(terms: Array<NonanalyticTerm>, delta: Double, tau: Double): Derivs`; `nonanalyticTerms(terms: Array<NonanalyticTermF32>, delta: Float, tau: Float): DerivsF32`

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.


### errorKind

**In plain words:** Decode a C error.

**Kotlin:** `errorKind(code: Int): ErrorKind`

**Inputs:** code

**Result:** error category /


### errorKindName

**In plain words:** Decode a C error name.

**Kotlin:** `errorKindName(code: Int): String`

**Inputs:** code

**Result:** category name /


### version

**In plain words:** Library version.

**Kotlin:** `version(): String`

**Inputs:** 

**Result:** native library version /


### ancillaryPressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Kotlin:** `ancillaryPressure(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Double): Double`; `ancillaryPressure(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, t: Float): Float`; `ancillaryPressure(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Measured): Uncertain`; `ancillaryPressurePropagate(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.


### ancillaryLiquidDensity

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Kotlin:** `ancillaryLiquidDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double`; `ancillaryLiquidDensity(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float`; `ancillaryLiquidDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain`; `ancillaryLiquidDensityPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.


### ancillaryVaporDensity

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Kotlin:** `ancillaryVaporDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double`; `ancillaryVaporDensity(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float`; `ancillaryVaporDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain`; `ancillaryVaporDensityPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.


### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Kotlin:** `state(fluid: Fluid, t: Double, rho: Double): StateValues`; `state(fluid: FluidF32, t: Float, rho: Float): StateValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.


### densityPt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Kotlin:** `densityPt(fluid: Fluid, p: Double, t: Double, phase: Int): Double`; `densityPt(fluid: FluidF32, p: Float, t: Float, phase: Int): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.


### flashPt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Kotlin:** `flashPt(fluid: Fluid, p: Double, t: Double): FlashValues`; `flashPt(fluid: FluidF32, p: Float, t: Float): FlashValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.


### saturationT

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Kotlin:** `saturationT(fluid: Fluid, t: Double, rhoL0: Double, vaporStart: Double): SaturationValues`; `saturationT(fluid: FluidF32, t: Float, rhoL0: Float, vaporStart: Float): SaturationValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.


### saturationP

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Kotlin:** `saturationP(fluid: Fluid, p: Double, t0: Double, rhoL0: Double, vaporStart: Double): SaturationPValues`; `saturationP(fluid: FluidF32, p: Float, t0: Float, rhoL0: Float, vaporStart: Float): SaturationPValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.


### virialB

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Kotlin:** `virialB(fluid: Fluid, t: Double): Double`; `virialB(fluid: FluidF32, t: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.


### virialC

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Kotlin:** `virialC(fluid: Fluid, t: Double): Double`; `virialC(fluid: FluidF32, t: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.


### boyleTemperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Kotlin:** `boyleTemperature(fluid: Fluid, tLo: Double, tHi: Double): Double`; `boyleTemperature(fluid: FluidF32, tLo: Float, tHi: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.


### surfaceTension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Kotlin:** `surfaceTension(terms: Array<AncillaryTerm>, tCrit: Double, t: Double): Double`; `surfaceTension(terms: Array<AncillaryTermF32>, tCrit: Float, t: Float): Float`; `surfaceTension(terms: Array<AncillaryTerm>, tCrit: Double, t: Measured): Uncertain`; `surfaceTensionPropagate(terms: Array<AncillaryTerm>, tCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.


### surfaceTensionDt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Kotlin:** `surfaceTensionDt(terms: Array<AncillaryTerm>, tCrit: Double, t: Double): Double`; `surfaceTensionDt(terms: Array<AncillaryTermF32>, tCrit: Float, t: Float): Float`; `surfaceTensionDt(terms: Array<AncillaryTerm>, tCrit: Double, t: Measured): Uncertain`; `surfaceTensionDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).


### ancillaryPressureDt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Kotlin:** `ancillaryPressureDt(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Double): Double`; `ancillaryPressureDt(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, t: Float): Float`; `ancillaryPressureDt(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Measured): Uncertain`; `ancillaryPressureDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.


### ancillaryLiquidDensityDt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Kotlin:** `ancillaryLiquidDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double`; `ancillaryLiquidDensityDt(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float`; `ancillaryLiquidDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain`; `ancillaryLiquidDensityDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).


### ancillaryVaporDensityDt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Kotlin:** `ancillaryVaporDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double`; `ancillaryVaporDensityDt(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float`; `ancillaryVaporDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain`; `ancillaryVaporDensityDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).


### ancillaryTemperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Kotlin:** `ancillaryTemperature(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, tMin: Double, p: Double): Double`; `ancillaryTemperature(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, tMin: Float, p: Float): Float`

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.


### sinhCoshTerms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Kotlin:** `sinhCoshTerms(sinh: Array<PlanckEinstein>, cosh: Array<PlanckEinstein>, tau: Double): Derivs`; `sinhCoshTerms(sinh: Array<PlanckEinsteinF32>, cosh: Array<PlanckEinsteinF32>, tau: Float): DerivsF32`

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.


### doubleExpTerms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Kotlin:** `doubleExpTerms(terms: Array<DoubleExpTerm>, delta: Double, tau: Double): Derivs`; `doubleExpTerms(terms: Array<DoubleExpTermF32>, delta: Float, tau: Float): DerivsF32`

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.


### spinodalDensities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Kotlin:** `spinodalDensities(fluid: Fluid, t: Double): Spinodal`; `spinodalDensities(fluid: FluidF32, t: Float): SpinodalF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.


### saturationPFromAncillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Kotlin:** `saturationPFromAncillary(fluid: Fluid, pressure: Array<AncillaryTerm>, liquid: Array<AncillaryTerm>, vapor: Array<AncillaryTerm>, tMin: Double, p: Double): SaturationPValues`; `saturationPFromAncillary(fluid: FluidF32, pressure: Array<AncillaryTermF32>, liquid: Array<AncillaryTermF32>, vapor: Array<AncillaryTermF32>, tMin: Float, p: Float): SaturationPValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.


### criticalPoint

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Kotlin:** `criticalPoint(fluid: Fluid, t0: Double, rho0: Double): CriticalPointValues`; `criticalPoint(fluid: FluidF32, t0: Float, rho0: Float): CriticalPointValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.


### saturationTFromAncillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Kotlin:** `saturationTFromAncillary(fluid: Fluid, liquid: Array<AncillaryTerm>, vapor: Array<AncillaryTerm>, t: Double): SaturationValues`; `saturationTFromAncillary(fluid: FluidF32, liquid: Array<AncillaryTermF32>, vapor: Array<AncillaryTermF32>, t: Float): SaturationValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.


### saturationTFromSpinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Kotlin:** `saturationTFromSpinodal(fluid: Fluid, t: Double): SaturationValues`; `saturationTFromSpinodal(fluid: FluidF32, t: Float): SaturationValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.


### stateDerived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Kotlin:** `stateDerived(fluid: Fluid, t: Double, rho: Double): StateDerivedValues`; `stateDerived(fluid: FluidF32, t: Float, rho: Float): StateDerivedValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.


### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Kotlin:** `vaporization(fluid: Fluid, t: Double, rhoL0: Double, rhoV0: Double): VaporizationValues`; `vaporization(fluid: FluidF32, t: Float, rhoL0: Float, rhoV0: Float): VaporizationValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.


### saturationSlopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Kotlin:** `saturationSlopes(fluid: Fluid, t: Double, liquid0: Double, vapor0: Double): SaturationSlopesValues`; `saturationSlopes(fluid: FluidF32, t: Float, liquid0: Float, vapor0: Float): SaturationSlopesValuesF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).


### flashPh

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Kotlin:** `flashPh(fluid: Fluid, p: Double, h: Double, tLo: Double, tHi: Double): PxFlash`; `flashPh(fluid: FluidF32, p: Float, h: Float, tLo: Float, tHi: Float): PxFlashF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.


### flashPs

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Kotlin:** `flashPs(fluid: Fluid, p: Double, s: Double, tLo: Double, tHi: Double): PxFlash`; `flashPs(fluid: FluidF32, p: Float, s: Float, tLo: Float, tHi: Float): PxFlashF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.


### flashTq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Kotlin:** `flashTq(fluid: Fluid, t: Double, quality: Double, rhoL0: Double, vaporStart: Double): QualityFlash`; `flashTq(fluid: FluidF32, t: Float, quality: Float, rhoL0: Float, vaporStart: Float): QualityFlashF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).


### flashPq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Kotlin:** `flashPq(fluid: Fluid, p: Double, quality: Double, t0: Double, rhoL0: Double, vaporStart: Double): QualityFlash`; `flashPq(fluid: FluidF32, p: Float, quality: Float, t0: Float, rhoL0: Float, vaporStart: Float): QualityFlashF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).


### flashTrho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Kotlin:** `flashTrho(fluid: Fluid, t: Double, rho: Double, rhoL0: Double, vaporStart: Double): DensityFlash`; `flashTrho(fluid: FluidF32, t: Float, rho: Float, rhoL0: Float, vaporStart: Float): DensityFlashF32`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.


### virialBDt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Kotlin:** `virialBDt(fluid: Fluid, t: Double): Double`; `virialBDt(fluid: FluidF32, t: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).


### jouleThomsonZeroDensity

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Kotlin:** `jouleThomsonZeroDensity(fluid: Fluid, t: Double): Double`; `jouleThomsonZeroDensity(fluid: FluidF32, t: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.


### jouleThomsonInversionZeroDensity

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Kotlin:** `jouleThomsonInversionZeroDensity(fluid: Fluid, tLo: Double, tHi: Double): Double`; `jouleThomsonInversionZeroDensity(fluid: FluidF32, tLo: Float, tHi: Float): Float`

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.


### reducingGerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Kotlin:** `reducingGerg(x: DoubleArray, pure: Array<PureCritical>, pairs: Array<GergPair>, dtDx: DoubleArray, drhoDx: DoubleArray): Reducing`; `reducingGerg(x: FloatArray, pure: Array<PureCriticalF32>, pairs: Array<GergPairF32>, dtDx: FloatArray, drhoDx: FloatArray): ReducingF32`

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.


### reducingLj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Kotlin:** `reducingLj(x: DoubleArray, pure: Array<PureCritical>, pairs: Array<LjPair>, dtDx: DoubleArray, drhoDx: DoubleArray): Reducing`; `reducingLj(x: FloatArray, pure: Array<PureCriticalF32>, pairs: Array<LjPairF32>, dtDx: FloatArray, drhoDx: FloatArray): ReducingF32`

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.


### mixtureAlpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Kotlin:** `mixtureAlpha(x: DoubleArray, components: Array<Component>, reducing: Reducing, delta: Double, tau: Double, idealDx: DoubleArray, residualDx: DoubleArray): MixtureValues`; `mixtureAlpha(x: FloatArray, components: Array<ComponentF32>, reducing: ReducingF32, delta: Float, tau: Float, idealDx: FloatArray, residualDx: FloatArray): MixtureValuesF32`

**Inputs:** `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.


### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Kotlin:** `departure(x: DoubleArray, pairs: Array<DeparturePair>, delta: Double, tau: Double, dx: DoubleArray): Derivs`; `departure(x: FloatArray, pairs: Array<DeparturePairF32>, delta: Float, tau: Float, dx: FloatArray): DerivsF32`

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component.

**Result:** A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction.


### mixtureAlphaDeparture

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Kotlin:** `mixtureAlphaDeparture(x: DoubleArray, components: Array<Component>, reducing: Reducing, delta: Double, tau: Double, idealDx: DoubleArray, residualDx: DoubleArray, pairs: Array<DeparturePair>): MixtureValues`; `mixtureAlphaDeparture(x: FloatArray, components: Array<ComponentF32>, reducing: ReducingF32, delta: Float, tau: Float, idealDx: FloatArray, residualDx: FloatArray, pairs: Array<DeparturePairF32>): MixtureValuesF32`

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.


### waterViscosity

**In plain words:** water viscosity.

**Kotlin:** `waterViscosity(t: Double, rho: Double): Double`; `waterViscosity(t: Float, rho: Float): Float`; `waterViscosity(t: Measured, rho: Measured): Uncertain`; `waterViscosityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** t, rho

**Result:** Pa s


### waterViscosityEnhanced

**In plain words:** water viscosity enhanced.

**Kotlin:** `waterViscosityEnhanced(t: Double, rho: Double, drhoDp: Double, drhoDpRef: Double): Double`; `waterViscosityEnhanced(t: Float, rho: Float, drhoDp: Float, drhoDpRef: Float): Float`; `waterViscosityEnhanced(t: Measured, rho: Measured, drhoDp: Measured, drhoDpRef: Measured): Uncertain`; `waterViscosityEnhancedPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** t, rho, drhoDp, drhoDpRef

**Result:** Pa s


### waterConductivity

**In plain words:** water conductivity.

**Kotlin:** `waterConductivity(t: Double, rho: Double): Double`; `waterConductivity(t: Float, rho: Float): Float`; `waterConductivity(t: Measured, rho: Measured): Uncertain`; `waterConductivityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** t, rho

**Result:** W/(m K)


### waterConductivityEnhanced

**In plain words:** water conductivity enhanced.

**Kotlin:** `waterConductivityEnhanced(t: Double, rho: Double, critical: WaterConductivityCritical): Double`; `waterConductivityEnhanced(t: Float, rho: Float, critical: WaterConductivityCriticalF32): Float`; `waterConductivityEnhanced(t: Measured, rho: Measured, cp: Measured, cv: Measured, viscosity: Measured, drhoDp: Measured, drhoDpRef: Measured): Uncertain`; `waterConductivityEnhancedPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** t, rho, critical

**Result:** W/(m K)


### meltingPressure

**In plain words:** melting pressure.

**Kotlin:** `meltingPressure(ice: Int, t: Double): Double`; `meltingPressure(ice: Int, t: Float): Float`; `meltingPressure(ice: Int, t: Measured): Uncertain`; `meltingPressurePropagate(ice: Int, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** ice, t

**Result:** Pa


### meltingRange

**In plain words:** melting range.

**Kotlin:** `meltingRange(ice: Int): MeltingRangeValues`; `meltingRange(ice: Int, precision: Float): MeltingRangeValuesF32`

**Inputs:** ice

**Result:** K bounds


### sublimationPressure

**In plain words:** sublimation pressure.

**Kotlin:** `sublimationPressure(t: Double): Double`; `sublimationPressure(t: Float): Float`; `sublimationPressure(t: Measured): Uncertain`; `sublimationPressurePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain`

**Inputs:** t

**Result:** Pa


<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
