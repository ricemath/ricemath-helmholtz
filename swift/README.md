# Helmholtz for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

<!-- swift-table:start -->
| C function | Swift call | Forms | Inputs with units | Result |
| --- | --- | --- | --- | --- |
| `alpha0` | `Helmholtz.alpha0(ideal:delta:tau:)` | Double, Float | `ideal` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `alphar` | `Helmholtz.alphar(residual:delta:tau:)` | Double, Float | `residual` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. |
| `power_terms` | `Helmholtz.powerTerms(terms:delta:tau:)` | Double, Float | `terms` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `gauss_terms` | `Helmholtz.gaussTerms(terms:delta:tau:)` | Double, Float | `terms` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `nonanalytic_terms` | `Helmholtz.nonanalyticTerms(terms:delta:tau:)` | Double, Float | `terms` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `ancillary_pressure` | `Helmholtz.ancillaryPressure(terms:tCrit:pCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `pCrit` (Pa), `t` (K) | Pressure in Pa. This is a fitted estimate, not a phase-balance solve. |
| `ancillary_liquid_density` | `Helmholtz.ancillaryLiquidDensity(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `rhoCrit` (mol/m³), `t` (K) | Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. |
| `ancillary_vapor_density` | `Helmholtz.ancillaryVaporDensity(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `rhoCrit` (mol/m³), `t` (K) | Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve. |
| `state` | `Helmholtz.state(fluid:t:rho:)` | Double, Float | `fluid` (no unit), `t` (K), `rho` (mol/m³) | A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units. |
| `density_pt` | `Helmholtz.densityPt(fluid:p:t:phase:)` | Double, Float | `fluid` (no unit), `p` (Pa), `t` (K), `phase` (no unit) | Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other. |
| `flash_pt` | `Helmholtz.flashPt(fluid:p:t:)` | Double, Float | `fluid` (no unit), `p` (Pa), `t` (K) | A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor. |
| `saturation_t` | `Helmholtz.saturationT(fluid:t:rhoL0:vaporStart:)` | Double, Float | `fluid` (no unit), `t` (K), `rhoL0` (mol/m³), `vaporStart` (mol/m³) | A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `saturation_p` | `Helmholtz.saturationP(fluid:p:t0:rhoL0:vaporStart:)` | Double, Float | `fluid` (no unit), `p` (Pa), `t0` (K), `rhoL0` (mol/m³), `vaporStart` (mol/m³) | A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100. |
| `virial_b` | `Helmholtz.virialB(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Second virial coefficient in m³/mol; either sign is allowed. |
| `virial_c` | `Helmholtz.virialC(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Third virial coefficient in m⁶/mol²; either sign is allowed. |
| `boyle_temperature` | `Helmholtz.boyleTemperature(fluid:tLo:tHi:)` | Double, Float | `fluid` (no unit), `tLo` (K), `tHi` (no unit) | A root temperature in K within the bracket; the interval can contain more than one root. |
| `water_viscosity` | `Helmholtz.waterViscosity(t:rho:)` | Double, Float, Measured | `t` (no unit), `rho` (no unit) | Viscosity in Pa s. |
| `water_viscosity_enhanced` | `Helmholtz.waterViscosityEnhanced(t:rho:drhoDp:drhoDpRef:)` | Double, Float, Measured | `t` (no unit), `rho` (no unit), `drhoDp` (no unit), `drhoDpRef` (no unit) | Viscosity in Pa s. |
| `water_conductivity` | `Helmholtz.waterConductivity(t:rho:)` | Double, Float, Measured | `t` (no unit), `rho` (no unit) | Conductivity in W/(m K). |
| `water_conductivity_enhanced` | `Helmholtz.waterConductivityEnhanced(t:rho:critical:)` | Double, Float, Measured | `t` (no unit), `rho` (no unit), `critical` (no unit) | Conductivity in W/(m K). |
| `melting_pressure` | `Helmholtz.meltingPressure(ice:t:)` | Double, Float, Measured | `ice` (no unit), `t` (no unit) | Melting pressure in Pa. |
| `melting_range` | `Helmholtz.meltingRange(ice:)` | Double, Float | `ice` (no unit) | Lowest and highest temperature in K. |
| `sublimation_pressure` | `Helmholtz.sublimationPressure(t:)` | Double, Float, Measured | `t` (no unit) | Sublimation pressure in Pa. |
| `surface_tension` | `Helmholtz.surfaceTension(terms:tCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `t` (K) | Surface tension in N/m; zero at the critical temperature. |
| `surface_tension_dt` | `Helmholtz.surfaceTensionDt(terms:tCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `t` (K) | Surface-tension slope in N/(m K). |
| `ancillary_pressure_dt` | `Helmholtz.ancillaryPressureDt(terms:tCrit:pCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `pCrit` (Pa), `t` (K) | Temperature slope in Pa/K. |
| `ancillary_liquid_density_dt` | `Helmholtz.ancillaryLiquidDensityDt(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `rhoCrit` (mol/m³), `t` (K) | Temperature slope in mol/(m³ K). |
| `ancillary_vapor_density_dt` | `Helmholtz.ancillaryVaporDensityDt(terms:tCrit:rhoCrit:t:)` | Double, Float, Measured | `terms` (no unit), `tCrit` (K), `rhoCrit` (mol/m³), `t` (K) | Temperature slope in mol/(m³ K). |
| `ancillary_temperature` | `Helmholtz.ancillaryTemperature(terms:tCrit:pCrit:tMin:p:)` | Double, Float | `terms` (no unit), `tCrit` (K), `pCrit` (Pa), `tMin` (K), `p` (Pa) | Estimated temperature in K within `[t_min, t_crit]`. |
| `sinh_cosh_terms` | `Helmholtz.sinhCoshTerms(sinh:cosh:tau:)` | Double, Float | `sinh` (no unit), `cosh` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros. |
| `double_exp_terms` | `Helmholtz.doubleExpTerms(terms:delta:tau:)` | Double, Float | `terms` (no unit), `delta` (no unit), `tau` (no unit) | A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros. |
| `spinodal_densities` | `Helmholtz.spinodalDensities(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`. |
| `saturation_p_from_ancillary` | `Helmholtz.saturationPFromAncillary(fluid:pressure:liquid:vapor:tMin:p:)` | Double, Float | `fluid` (no unit), `pressure` (no unit), `liquid` (no unit), `vapor` (no unit), `tMin` (K), `p` (Pa) | A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count. |
| `critical_point` | `Helmholtz.criticalPoint(fluid:t0:rho0:)` | Double, Float | `fluid` (no unit), `t0` (K), `rho0` (mol/m³) | The critical temperature in K, density in mol/m³, pressure in Pa and the step count. |
| `saturation_t_from_ancillary` | `Helmholtz.saturationTFromAncillary(fluid:liquid:vapor:t:)` | Double, Float | `fluid` (no unit), `liquid` (no unit), `vapor` (no unit), `t` (K) | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `saturation_t_from_spinodal` | `Helmholtz.saturationTFromSpinodal(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Saturation pressure in Pa, both densities in mol/m³ and the step count. |
| `state_derived` | `Helmholtz.stateDerived(fluid:t:rho:)` | Double, Float | `fluid` (no unit), `t` (K), `rho` (mol/m³) | A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units. |
| `vaporization` | `Helmholtz.vaporization(fluid:t:rhoL0:rhoV0:)` | Double, Float | `fluid` (no unit), `t` (K), `rhoL0` (mol/m³), `rhoV0` (no unit) | A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K. |
| `saturation_slopes` | `Helmholtz.saturationSlopes(fluid:t:liquid0:vapor0:)` | Double, Float | `fluid` (no unit), `t` (K), `liquid0` (mol/m³), `vapor0` (no unit) | A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K). |
| `flash_ph` | `Helmholtz.flashPh(fluid:p:h:tLo:tHi:)` | Double, Float | `fluid` (no unit), `p` (Pa), `h` (J/mol), `tLo` (K), `tHi` (no unit) | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flash_ps` | `Helmholtz.flashPs(fluid:p:s:tLo:tHi:)` | Double, Float | `fluid` (no unit), `p` (Pa), `s` (J/(mol K)), `tLo` (K), `tHi` (no unit) | A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase. |
| `flash_tq` | `Helmholtz.flashTq(fluid:t:quality:rhoL0:vaporStart:)` | Double, Float | `fluid` (no unit), `t` (K), `quality` (no unit), `rhoL0` (mol/m³), `vaporStart` (mol/m³) | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flash_pq` | `Helmholtz.flashPq(fluid:p:quality:t0:rhoL0:vaporStart:)` | Double, Float | `fluid` (no unit), `p` (Pa), `quality` (no unit), `t0` (K), `rhoL0` (mol/m³), `vaporStart` (mol/m³) | A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K). |
| `flash_trho` | `Helmholtz.flashTrho(fluid:t:rho:rhoL0:vaporStart:)` | Double, Float | `fluid` (no unit), `t` (K), `rho` (mol/m³), `rhoL0` (mol/m³), `vaporStart` (mol/m³) | A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`. |
| `virial_b_dt` | `Helmholtz.virialBDt(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Temperature derivative of the second virial coefficient in m³/(mol K). |
| `joule_thomson_zero_density` | `Helmholtz.jouleThomsonZeroDensity(fluid:t:)` | Double, Float | `fluid` (no unit), `t` (K) | Limiting Joule-Thomson coefficient in K/Pa. |
| `joule_thomson_inversion_zero_density` | `Helmholtz.jouleThomsonInversionZeroDensity(fluid:tLo:tHi:)` | Double, Float | `fluid` (no unit), `tLo` (K), `tHi` (no unit) | A root temperature in K within the bracket; the interval can contain more than one root. |
| `ancillary_pressure_propagate` | `Helmholtz.ancillaryPressurePropagate(terms:tCrit:pCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `pCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in Pa with its standard deviation and an optional warning and the gradient. |
| `ancillary_pressure_dt_propagate` | `Helmholtz.ancillaryPressureDtPropagate(terms:tCrit:pCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `pCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in Pa/K with its standard deviation and an optional warning and the gradient. |
| `ancillary_liquid_density_propagate` | `Helmholtz.ancillaryLiquidDensityPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `rhoCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in mol/m^3 with its standard deviation and an optional warning and the gradient. |
| `ancillary_liquid_density_dt_propagate` | `Helmholtz.ancillaryLiquidDensityDtPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `rhoCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in mol/(m^3 K) with its standard deviation and an optional warning and the gradient. |
| `ancillary_vapor_density_propagate` | `Helmholtz.ancillaryVaporDensityPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `rhoCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in mol/m^3 with its standard deviation and an optional warning and the gradient. |
| `ancillary_vapor_density_dt_propagate` | `Helmholtz.ancillaryVaporDensityDtPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `rhoCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in mol/(m^3 K) with its standard deviation and an optional warning and the gradient. |
| `surface_tension_propagate` | `Helmholtz.surfaceTensionPropagate(terms:tCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in N/m with its standard deviation and an optional warning and the gradient. |
| `surface_tension_dt_propagate` | `Helmholtz.surfaceTensionDtPropagate(terms:tCrit:value:stdDev:correlation:)` | Double, Float, Propagate | `terms` (no unit), `tCrit` (no unit), `value` (no unit), `stdDev` (K), `correlation` (no unit) | The value in N/(m K) with its standard deviation and an optional warning and the gradient. |
| `water_viscosity_propagate` | `Helmholtz.waterViscosityPropagate(value:stdDev:correlation:)` | Double, Float, Propagate | `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
| `water_viscosity_enhanced_propagate` | `Helmholtz.waterViscosityEnhancedPropagate(value:stdDev:correlation:)` | Double, Float, Propagate | `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
| `water_conductivity_propagate` | `Helmholtz.waterConductivityPropagate(value:stdDev:correlation:)` | Double, Float, Propagate | `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
| `water_conductivity_enhanced_propagate` | `Helmholtz.waterConductivityEnhancedPropagate(value:stdDev:correlation:)` | Double, Float, Propagate | `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
| `sublimation_pressure_propagate` | `Helmholtz.sublimationPressurePropagate(value:stdDev:correlation:)` | Double, Float, Propagate | `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
| `melting_pressure_propagate` | `Helmholtz.meltingPressurePropagate(ice:value:stdDev:correlation:)` | Double, Float, Propagate | `ice` (no unit), `value` (no unit), `stdDev` (no unit), `correlation` (no unit) | The value with its standard deviation and an optional warning, and the full gradient. |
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

<!-- swift-table:end -->

<!-- swift-sections:start -->
Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, ancillary_pressure_u, ancillary_pressure_u_f32, ancillary_pressure_dt_u, ancillary_pressure_dt_u_f32, ancillary_liquid_density_u, ancillary_liquid_density_u_f32, ancillary_liquid_density_dt_u, ancillary_liquid_density_dt_u_f32, ancillary_vapor_density_u, ancillary_vapor_density_u_f32, ancillary_vapor_density_dt_u, ancillary_vapor_density_dt_u_f32, surface_tension_u, surface_tension_u_f32, surface_tension_dt_u, surface_tension_dt_u_f32, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, Measured::new, Measured::exact, Measured::value, Measured::std_dev, check_correlation, propagate, melting_pressure_u, melting_pressure_u_f32, sublimation_pressure_u, sublimation_pressure_u_f32, water_viscosity_u, water_viscosity_u_f32, water_viscosity_enhanced_u, water_viscosity_enhanced_u_f32, water_conductivity_u, water_conductivity_u_f32, water_conductivity_enhanced_u, water_conductivity_enhanced_u_f32, WaterConductivityCriticalU::new_u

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

### ancillaryPressurePropagate

**In plain words:** Finds the saturation pressure in Pa and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryPressurePropagate(terms:tCrit:pCrit:value:stdDev:correlation:)`

### ancillaryPressureDtPropagate

**In plain words:** Finds the slope of the saturation pressure in Pa/K and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryPressureDtPropagate(terms:tCrit:pCrit:value:stdDev:correlation:)`

### ancillaryLiquidDensityPropagate

**In plain words:** Finds the saturated liquid density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryLiquidDensityPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)`

### ancillaryLiquidDensityDtPropagate

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryLiquidDensityDtPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)`

### ancillaryVaporDensityPropagate

**In plain words:** Finds the saturated vapor density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryVaporDensityPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)`

### ancillaryVaporDensityDtPropagate

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.ancillaryVaporDensityDtPropagate(terms:tCrit:rhoCrit:value:stdDev:correlation:)`

### surfaceTensionPropagate

**In plain words:** Finds the surface tension in N/m and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.surfaceTensionPropagate(terms:tCrit:value:stdDev:correlation:)`

### surfaceTensionDtPropagate

**In plain words:** Finds the slope of the surface tension in N/(m K) and its full gradient from arrays of value and standard deviation of the temperature.

**Swift:** `Helmholtz.surfaceTensionDtPropagate(terms:tCrit:value:stdDev:correlation:)`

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

### meltingPressurePropagate

**In plain words:** Finds the melting pressure in Pa and its full gradient from arrays of value and standard deviation of ice, t.

**Swift:** `Helmholtz.meltingPressurePropagate(ice:value:stdDev:correlation:)`

### sublimationPressurePropagate

**In plain words:** Finds the sublimation pressure in Pa and its full gradient from arrays of value and standard deviation of t.

**Swift:** `Helmholtz.sublimationPressurePropagate(value:stdDev:correlation:)`

### waterViscosityPropagate

**In plain words:** Finds the dynamic viscosity in Pa s and its full gradient from arrays of value and standard deviation of t, rho.

**Swift:** `Helmholtz.waterViscosityPropagate(value:stdDev:correlation:)`

### waterViscosityEnhancedPropagate

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s and its full gradient from arrays of value and standard deviation of t, rho, drho_dp, drho_dp_ref.

**Swift:** `Helmholtz.waterViscosityEnhancedPropagate(value:stdDev:correlation:)`

### waterConductivityPropagate

**In plain words:** Finds the thermal conductivity in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho.

**Swift:** `Helmholtz.waterConductivityPropagate(value:stdDev:correlation:)`

### waterConductivityEnhancedPropagate

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref.

**Swift:** `Helmholtz.waterConductivityEnhancedPropagate(value:stdDev:correlation:)`

<!-- swift-sections:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
