# Helmholtz for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This package lets a Swift 6 program on Linux calculate the properties of liquids and gases.
You supply your own fluid model. The package includes no data for real substances.
It calls the C shared library of this project, `ricemath_helmholtz_capi`, with one Swift function for each C function.
The module is `RiceMathHelmholtz`. It needs no other package.
This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not on a package index. Use it as a path dependency.

## Install

Build the C library with cargo. Run these steps from the root of the repository:

```text
cargo build --release -p ricemath-helmholtz-capi
```

This makes `target/release/libricemath_helmholtz_capi.so`.
Then add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "path/to/ricemath-helmholtz/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathHelmholtz", package: "swift")]),
]
```

The package name in a path dependency is the name of the folder, `swift`.
Tell the linker where the C library is, for the build and for the run:

```text
swift build -Xlinker -L -Xlinker /path/to/ricemath-helmholtz/target/release \
    -Xlinker -rpath -Xlinker /path/to/ricemath-helmholtz/target/release
```

## Example

This program calls the ordinary-water viscosity three times: with plain numbers, with measured numbers
that have a standard deviation, and with an input that the library rejects.

```swift
import RiceMathHelmholtz

do {
    let viscosity = try Helmholtz.waterViscosity(t: 298.15, rho: 998.0)
    print("viscosity = \(viscosity) Pa s")
    let measured = try Helmholtz.waterViscosity(
        t: Measured(value: 298.15, stdDev: 0.5), rho: Measured(value: 998.0, stdDev: 1.0))
    print("viscosity = \(measured.value) Pa s, standard deviation \(measured.stdDev) Pa s")
    print("note: \(measured.note) \"\(measured.noteText)\"")
    _ = try Helmholtz.waterViscosity(t: -1.0, rho: 998.0)
} catch let error as HelmholtzError {
    print("error kind: \(error.kind)")
    print("field: \(error.field)")
}
```

It prints this:

```text
viscosity = 0.0008897351001498009 Pa s
viscosity = 0.0008897351001498009 Pa s, standard deviation 1.01528731345617e-05 Pa s
note: 0 "no note"
error kind: invalidInput
field: t
```

## Measured inputs

A `Measured` value holds a number and its standard deviation.
Give `Measured` values to a function to get a `MeasuredOut` result: its `value`, its `stdDev` and a `note`.
`note` is 0 when there is nothing to report. Else `noteText` gives a short text.
A note is not an error: the call returns a result. Always read the `note` of a result.
The `value` has the same bits as the plain call. When all inputs have a standard deviation of 0, `stdDev` is 0.
The `Propagate` forms take arrays of values and standard deviations, and an optional correlation table,
and also return the gradient of the result by the inputs.
Read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Errors

A rejected calculation throws a `HelmholtzError`.
Its `kind` is one of `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`,
`badStdDev`, `badCorrelation` and `unavailable`.
`field` names the input or model field. `reason` tells why the library rejected it.
`position` is the zero-based place of the input in the C signature, or `nil`.
`code` is the raw C status code.
A call with an array of the wrong length throws `invalidInput` before the C library runs.

## Memory and threads

Each call copies its inputs. A result keeps no native memory.
The C library has no state, so calls can run on different threads at the same time.
Do not change an input array while a call reads it.
The units are molar SI: K, mol/m³, Pa, J/mol, J/(mol K), kg/mol and m/s.
The ordinary-water functions use mass SI units.

## Functions

The functions are static functions of `Helmholtz`, with lowerCamelCase names and one label for each input.
Each C function with the suffix `_f32` is the `Float` form of the same Swift function.
Each C function with the suffix `_u` is the form that takes `Measured` values.
Each C function with the suffix `_propagate` is the `Propagate` form.
Results are `Double`, `Float` or Swift structs that have the fields of the C records, in lowerCamelCase.
A fluid, an ideal part and a residual part are Swift structs with arrays; the package makes the C records for each call.
Phase codes are `Int32`: 0 is liquid, 1 is vapor and 2 is stable; for a flash, 2 is supercritical.
`Helmholtz.version()` returns the version of the C library, `Helmholtz.errorKind(code:)` gives the kind of a status code,
and `Helmholtz.errorKindName(code:)` gives its C name.
The C library has no bulk or batch call in this release.
The mixture functions and the functions that take lists of mixture components are not in this package:
call them through the page [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md).
The file `swift/not-in-this-package.tsv` lists each C function with no Swift call, and the reason.

<!-- swift-table:start -->
| C function | Swift call | Forms | Inputs with units | Result |
| --- | --- | --- | --- | --- |
| `alpha0` | `Helmholtz.alpha0(ideal:delta:tau:)` | Double, Float | `ideal`, `delta`, `tau`: `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `alphar` | `Helmholtz.alphar(residual:delta:tau:)` | Double, Float | `residual`, `delta`, `tau`: `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `power_terms` | `Helmholtz.powerTerms(terms:delta:tau:)` | Double, Float | `terms`, `delta`, `tau`: `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `gauss_terms` | `Helmholtz.gaussTerms(terms:delta:tau:)` | Double, Float | `terms`, `delta`, `tau`: `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `nonanalytic_terms` | `Helmholtz.nonanalyticTerms(terms:delta:tau:)` | Double, Float | `terms`, `delta`, `tau`: `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `ancillary_pressure` | `Helmholtz.ancillaryPressure(terms:tCrit:pCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `pCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. | Pressure in Pa. This is a fitted estimate, not a phase-balance solve. |
| `ancillary_liquid_density` | `Helmholtz.ancillaryLiquidDensity(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `rhoCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. |
| `ancillary_vapor_density` | `Helmholtz.ancillaryVaporDensity(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `rhoCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. |
| `state` | `Helmholtz.state(fluid:t:rho:)` | Double, Float | `fluid`, `t`, `rho`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). | A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units. |
| `density_pt` | `Helmholtz.densityPt(fluid:p:t:phase:)` | Double, Float | `fluid`, `p`, `t`, `phase`: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units. | Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other. |
| `flash_pt` | `Helmholtz.flashPt(fluid:p:t:)` | Double, Float | `fluid`, `p`, `t`: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. | A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor. |
| `saturation_t` | `Helmholtz.saturationT(fluid:t:rhoL0:vaporStart:)` | Double, Float | `fluid`, `t`, `rhoL0`, `vaporStart`: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `saturation_p` | `Helmholtz.saturationP(fluid:p:t0:rhoL0:vaporStart:)` | Double, Float | `fluid`, `p`, `t0`, `rhoL0`, `vaporStart`: `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `virial_b` | `Helmholtz.virialB(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Second virial coefficient in m³/mol; either sign is allowed. |
| `virial_c` | `Helmholtz.virialC(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Third virial coefficient in m⁶/mol²; either sign is allowed. |
| `boyle_temperature` | `Helmholtz.boyleTemperature(fluid:tLo:tHi:)` | Double, Float | `fluid`, `tLo`, `tHi`: `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. | A root temperature in K within the bracket; the interval can contain more than one root. |
| `water_viscosity` | `Helmholtz.waterViscosity(t:rho:)` | Double, Float, Measured, Propagate | `t`, `rho`: t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs. | Viscosity in Pa s. |
| `water_viscosity_enhanced` | `Helmholtz.waterViscosityEnhanced(t:rho:drhoDp:drhoDpRef:)` | Double, Float, Measured, Propagate | `t`, `rho`, `drhoDp`, `drhoDpRef`: t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs. | Viscosity in Pa s. |
| `water_conductivity` | `Helmholtz.waterConductivity(t:rho:)` | Double, Float, Measured, Propagate | `t`, `rho`: t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs. | Conductivity in W/(m K). |
| `water_conductivity_enhanced` | `Helmholtz.waterConductivityEnhanced(t:rho:critical:)` | Double, Float, Measured, Propagate | `t`, `rho`, `critical`: t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs. | Conductivity in W/(m K). |
| `melting_pressure` | `Helmholtz.meltingPressure(ice:t:)` | Double, Float, Measured, Propagate | `ice`, `t`: ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form. | Melting pressure in Pa. |
| `melting_range` | `Helmholtz.meltingRange(ice:)` | Double, Float | `ice`: ice, one of Ih, III, V, VI, VII. | Lowest and highest temperature in K. |
| `sublimation_pressure` | `Helmholtz.sublimationPressure(t:)` | Double, Float, Measured, Propagate | `t`: t in K, finite, from 50 K to 273.16 K. | Sublimation pressure in Pa. |
| `surface_tension` | `Helmholtz.surfaceTension(terms:tCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `t`: `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. | Surface tension in N/m; zero at the critical temperature. |
| `surface_tension_dt` | `Helmholtz.surfaceTensionDt(terms:tCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `t`: `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. | Surface-tension slope in N/(m K). |
| `ancillary_pressure_dt` | `Helmholtz.ancillaryPressureDt(terms:tCrit:pCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `pCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in Pa/K. |
| `ancillary_liquid_density_dt` | `Helmholtz.ancillaryLiquidDensityDt(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `rhoCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in mol/(m³ K). |
| `ancillary_vapor_density_dt` | `Helmholtz.ancillaryVaporDensityDt(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured, Propagate | `terms`, `tCrit`, `rhoCrit`, `t`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. | Temperature slope in mol/(m³ K). |
| `ancillary_temperature` | `Helmholtz.ancillaryTemperature(terms:tCrit:pCrit:tMin:p:)` | Double, Float | `terms`, `tCrit`, `pCrit`, `tMin`, `p`: `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval. | Estimated temperature in K within `[t_min, t_crit]`. |
| `sinh_cosh_terms` | `Helmholtz.sinhCoshTerms(sinh:cosh:tau:)` | Double, Float | `sinh`, `cosh`, `tau`: `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros. |
| `double_exp_terms` | `Helmholtz.doubleExpTerms(terms:delta:tau:)` | Double, Float | `terms`, `delta`, `tau`: `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `spinodal_densities` | `Helmholtz.spinodalDensities(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`. |
| `saturation_p_from_ancillary` | `Helmholtz.saturationPFromAncillary(fluid:pressure:liquid:vapor:tMin:p:)` | Double, Float | `fluid`, `pressure`, `liquid`, `vapor`, `tMin`, `p`: `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts. | A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count. |
| `critical_point` | `Helmholtz.criticalPoint(fluid:t0:rho0:)` | Double, Float | `fluid`, `t0`, `rho0`: `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`. | The critical temperature in K, density in mol/m³, pressure in Pa and the step count. |
| `saturation_t_from_ancillary` | `Helmholtz.saturationTFromAncillary(fluid:liquid:vapor:t:)` | Double, Float | `fluid`, `liquid`, `vapor`, `t`: `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature. | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `saturation_t_from_spinodal` | `Helmholtz.saturationTFromSpinodal(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature. | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `state_derived` | `Helmholtz.stateDerived(fluid:t:rho:)` | Double, Float | `fluid`, `t`, `rho`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). | A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units. |
| `vaporization` | `Helmholtz.vaporization(fluid:t:rhoL0:rhoV0:)` | Double, Float | `fluid`, `t`, `rhoL0`, `rhoV0`: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K. |
| `saturation_slopes` | `Helmholtz.saturationSlopes(fluid:t:liquid0:vapor0:)` | Double, Float | `fluid`, `t`, `liquid0`, `vapor0`: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence. | A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K). |
| `flash_ph` | `Helmholtz.flashPh(fluid:p:h:tLo:tHi:)` | Double, Float | `fluid`, `p`, `h`, `tLo`, `tHi`: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flash_ps` | `Helmholtz.flashPs(fluid:p:s:tLo:tHi:)` | Double, Float | `fluid`, `p`, `s`, `tLo`, `tHi`: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flash_tq` | `Helmholtz.flashTq(fluid:t:quality:rhoL0:vaporStart:)` | Double, Float | `fluid`, `t`, `quality`, `rhoL0`, `vaporStart`: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flash_pq` | `Helmholtz.flashPq(fluid:p:quality:t0:rhoL0:vaporStart:)` | Double, Float | `fluid`, `p`, `quality`, `t0`, `rhoL0`, `vaporStart`: `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flash_trho` | `Helmholtz.flashTrho(fluid:t:rho:rhoL0:vaporStart:)` | Double, Float | `fluid`, `t`, `rho`, `rhoL0`, `vaporStart`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature. | A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`. |
| `virial_b_dt` | `Helmholtz.virialBDt(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Temperature derivative of the second virial coefficient in m³/(mol K). |
| `joule_thomson_zero_density` | `Helmholtz.jouleThomsonZeroDensity(fluid:t:)` | Double, Float | `fluid`, `t`: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. | Limiting Joule-Thomson coefficient in K/Pa. |
| `joule_thomson_inversion_zero_density` | `Helmholtz.jouleThomsonInversionZeroDensity(fluid:tLo:tHi:)` | Double, Float | `fluid`, `tLo`, `tHi`: `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. | A root temperature in K within the bracket; the interval can contain more than one root. |
| `reducing_gerg` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `reducing_gerg_f32` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `reducing_lj` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `reducing_lj_f32` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `mixture_alpha` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `mixture_alpha_f32` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `departure` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `departure_f32` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `mixture_alpha_departure` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `mixture_alpha_departure_f32` | not in this package | - | - | arrays of numbers that are not value, std_dev or correlation |
| `ancillary_pressure_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_pressure_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_liquid_density_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_liquid_density_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_vapor_density_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_vapor_density_i64` | not in this package | - | - | the forms of this language come with its own task |
| `surface_tension_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `surface_tension_i64` | not in this package | - | - | the forms of this language come with its own task |
| `surface_tension_dt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `surface_tension_dt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_pressure_dt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_pressure_dt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_liquid_density_dt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_liquid_density_dt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_vapor_density_dt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_vapor_density_dt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `critical_point_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `critical_point_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_from_ancillary_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_from_ancillary_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_from_spinodal_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_from_spinodal_i64` | not in this package | - | - | the forms of this language come with its own task |
| `density_pt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `density_pt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `spinodal_densities_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `spinodal_densities_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_pt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_pt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_ph_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_ph_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_ps_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_ps_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_tq_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_tq_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_pq_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_pq_i64` | not in this package | - | - | the forms of this language come with its own task |
| `flash_trho_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `flash_trho_i64` | not in this package | - | - | the forms of this language come with its own task |
| `alpha0_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `alpha0_i64` | not in this package | - | - | the forms of this language come with its own task |
| `sinh_cosh_terms_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `sinh_cosh_terms_i64` | not in this package | - | - | the forms of this language come with its own task |
| `power_terms_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `power_terms_i64` | not in this package | - | - | the forms of this language come with its own task |
| `gauss_terms_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `gauss_terms_i64` | not in this package | - | - | the forms of this language come with its own task |
| `nonanalytic_terms_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `nonanalytic_terms_i64` | not in this package | - | - | the forms of this language come with its own task |
| `alphar_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `alphar_i64` | not in this package | - | - | the forms of this language come with its own task |
| `double_exp_terms_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `double_exp_terms_i64` | not in this package | - | - | the forms of this language come with its own task |
| `vaporization_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `vaporization_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_slopes_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_slopes_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_t_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_p_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_p_i64` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_temperature_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `ancillary_temperature_i64` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_p_from_ancillary_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `saturation_p_from_ancillary_i64` | not in this package | - | - | the forms of this language come with its own task |
| `state_derived_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `state_derived_i64` | not in this package | - | - | the forms of this language come with its own task |
| `state_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `state_i64` | not in this package | - | - | the forms of this language come with its own task |
| `virial_b_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `virial_b_i64` | not in this package | - | - | the forms of this language come with its own task |
| `virial_c_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `virial_c_i64` | not in this package | - | - | the forms of this language come with its own task |
| `boyle_temperature_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `boyle_temperature_i64` | not in this package | - | - | the forms of this language come with its own task |
| `virial_b_dt_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `virial_b_dt_i64` | not in this package | - | - | the forms of this language come with its own task |
| `joule_thomson_zero_density_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `joule_thomson_zero_density_i64` | not in this package | - | - | the forms of this language come with its own task |
| `joule_thomson_inversion_zero_density_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `joule_thomson_inversion_zero_density_i64` | not in this package | - | - | the forms of this language come with its own task |
| `water_conductivity_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `water_conductivity_i64` | not in this package | - | - | the forms of this language come with its own task |
| `water_conductivity_enhanced_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `water_conductivity_enhanced_i64` | not in this package | - | - | the forms of this language come with its own task |
| `melting_pressure_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `melting_pressure_i64` | not in this package | - | - | the forms of this language come with its own task |
| `sublimation_pressure_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `sublimation_pressure_i64` | not in this package | - | - | the forms of this language come with its own task |
| `water_viscosity_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `water_viscosity_i64` | not in this package | - | - | the forms of this language come with its own task |
| `water_viscosity_enhanced_ratio` | not in this package | - | - | the forms of this language come with its own task |
| `water_viscosity_enhanced_i64` | not in this package | - | - | the forms of this language come with its own task |

<!-- swift-table:end -->

<!-- swift-sections:start -->
Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, density_pt_u, virial_b_u, virial_c_u, joule_thomson_zero_density_u, ancillary_temperature_u, ancillary_pressure_u, ancillary_pressure_u_f32, ancillary_pressure_propagate, ancillary_pressure_dt_u, ancillary_pressure_dt_u_f32, ancillary_pressure_dt_propagate, ancillary_liquid_density_u, ancillary_liquid_density_u_f32, ancillary_liquid_density_propagate, ancillary_liquid_density_dt_u, ancillary_liquid_density_dt_u_f32, ancillary_liquid_density_dt_propagate, ancillary_vapor_density_u, ancillary_vapor_density_u_f32, ancillary_vapor_density_propagate, ancillary_vapor_density_dt_u, ancillary_vapor_density_dt_u_f32, ancillary_vapor_density_dt_propagate, surface_tension_u, surface_tension_u_f32, surface_tension_propagate, surface_tension_dt_u, surface_tension_dt_u_f32, surface_tension_dt_propagate, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, Measured::new, Measured::exact, Measured::value, Measured::std_dev, check_correlation, propagate, melting_pressure_u, melting_pressure_u_f32, melting_pressure_propagate, sublimation_pressure_u, sublimation_pressure_u_f32, sublimation_pressure_propagate, water_viscosity_u, water_viscosity_u_f32, water_viscosity_propagate, water_viscosity_enhanced_u, water_viscosity_enhanced_u_f32, water_viscosity_enhanced_propagate, water_conductivity_u, water_conductivity_u_f32, water_conductivity_propagate, water_conductivity_enhanced_u, water_conductivity_enhanced_u_f32, water_conductivity_enhanced_propagate, WaterConductivityCriticalU::new_u

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Swift:** `Helmholtz.alpha0(ideal:delta:tau:)`

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Swift:** `Helmholtz.alphar(residual:delta:tau:)`

### powerTerms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Swift:** `Helmholtz.powerTerms(terms:delta:tau:)`

### gaussTerms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Swift:** `Helmholtz.gaussTerms(terms:delta:tau:)`

### nonanalyticTerms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Swift:** `Helmholtz.nonanalyticTerms(terms:delta:tau:)`

### doubleExpTerms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Swift:** `Helmholtz.doubleExpTerms(terms:delta:tau:)`

### sinhCoshTerms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Swift:** `Helmholtz.sinhCoshTerms(sinh:cosh:tau:)`

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Swift:** `Helmholtz.state(fluid:t:rho:)`

### stateDerived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Swift:** `Helmholtz.stateDerived(fluid:t:rho:)`

### densityPt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Swift:** `Helmholtz.densityPt(fluid:p:t:phase:)`

### spinodalDensities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Swift:** `Helmholtz.spinodalDensities(fluid:t:)`

### flashPt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Swift:** `Helmholtz.flashPt(fluid:p:t:)`

### criticalPoint

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Swift:** `Helmholtz.criticalPoint(fluid:t0:rho0:)`

### saturationTFromAncillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Swift:** `Helmholtz.saturationTFromAncillary(fluid:liquid:vapor:t:)`

### saturationTFromSpinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Swift:** `Helmholtz.saturationTFromSpinodal(fluid:t:)`

### saturationT

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Swift:** `Helmholtz.saturationT(fluid:t:rhoL0:vaporStart:)`

### saturationP

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Swift:** `Helmholtz.saturationP(fluid:p:t0:rhoL0:vaporStart:)`

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Swift:** `Helmholtz.vaporization(fluid:t:rhoL0:rhoV0:)`

### saturationSlopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Swift:** `Helmholtz.saturationSlopes(fluid:t:liquid0:vapor0:)`

### flashPh

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Swift:** `Helmholtz.flashPh(fluid:p:h:tLo:tHi:)`

### flashPs

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Swift:** `Helmholtz.flashPs(fluid:p:s:tLo:tHi:)`

### flashTq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Swift:** `Helmholtz.flashTq(fluid:t:quality:rhoL0:vaporStart:)`

### flashPq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Swift:** `Helmholtz.flashPq(fluid:p:quality:t0:rhoL0:vaporStart:)`

### flashTrho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Swift:** `Helmholtz.flashTrho(fluid:t:rho:rhoL0:vaporStart:)`

### ancillaryPressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Swift:** `Helmholtz.ancillaryPressure(terms:tCrit:pCrit:t:)`

### ancillaryLiquidDensity

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Swift:** `Helmholtz.ancillaryLiquidDensity(terms:tCrit:rhoCrit:t:)`

### ancillaryVaporDensity

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Swift:** `Helmholtz.ancillaryVaporDensity(terms:tCrit:rhoCrit:t:)`

### ancillaryPressureDt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Swift:** `Helmholtz.ancillaryPressureDt(terms:tCrit:pCrit:t:)`

### ancillaryLiquidDensityDt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Swift:** `Helmholtz.ancillaryLiquidDensityDt(terms:tCrit:rhoCrit:t:)`

### ancillaryVaporDensityDt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Swift:** `Helmholtz.ancillaryVaporDensityDt(terms:tCrit:rhoCrit:t:)`

### surfaceTension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Swift:** `Helmholtz.surfaceTension(terms:tCrit:t:)`

### surfaceTensionDt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Swift:** `Helmholtz.surfaceTensionDt(terms:tCrit:t:)`

### ancillaryTemperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Swift:** `Helmholtz.ancillaryTemperature(terms:tCrit:pCrit:tMin:p:)`

### saturationPFromAncillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Swift:** `Helmholtz.saturationPFromAncillary(fluid:pressure:liquid:vapor:tMin:p:)`

### virialB

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Swift:** `Helmholtz.virialB(fluid:t:)`

### virialC

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Swift:** `Helmholtz.virialC(fluid:t:)`

### virialBDt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Swift:** `Helmholtz.virialBDt(fluid:t:)`

### jouleThomsonZeroDensity

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Swift:** `Helmholtz.jouleThomsonZeroDensity(fluid:t:)`

### boyleTemperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Swift:** `Helmholtz.boyleTemperature(fluid:tLo:tHi:)`

### jouleThomsonInversionZeroDensity

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Swift:** `Helmholtz.jouleThomsonInversionZeroDensity(fluid:tLo:tHi:)`

### waterViscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Swift:** `Helmholtz.waterViscosity(t:rho:)`

### waterConductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Swift:** `Helmholtz.waterConductivity(t:rho:)`

### waterViscosityEnhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Swift:** `Helmholtz.waterViscosityEnhanced(t:rho:drhoDp:drhoDpRef:)`

### waterConductivityEnhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Swift:** `Helmholtz.waterConductivityEnhanced(t:rho:critical:)`

### meltingPressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Swift:** `Helmholtz.meltingPressure(ice:t:)`

### meltingRange

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Swift:** `Helmholtz.meltingRange(ice:)`

### sublimationPressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Swift:** `Helmholtz.sublimationPressure(t:)`

<!-- swift-sections:end -->

## Release notes

First release of the Swift package: Swift 6 on Linux, with a Swift call for each C function except the mixture functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
