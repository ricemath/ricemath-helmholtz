# ricemathhelmholtz for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
Use a model whose range covers your conditions.

## Install

The package calls the RiceMath C library. Download the C archive for your system from
[the releases page](https://github.com/ricemath/ricemath-helmholtz/releases) and extract it.
Then install the package from the source folder `r`, and tell the installer where the library is:

```sh
RICEMATH_HELMHOLTZ_LIBDIR=/path/to/library R CMD INSTALL r
```

The package needs R 4.0 or later and a C compiler.

## Example

This example uses a made-up gas that follows the ideal gas law.
Temperature is in kelvin and density is in moles per cubic metre.

```r
library(ricemathhelmholtz)
fluid <- list(t_red = 1, rho_red = 1, r = 8.314462618, molar_mass = 0.028,
              t_crit = 150, p_crit = 5e6, rho_crit = 10000, rho_max = 40000,
              ideal = list(a1 = 0, a2 = 0, c = 2.5, power = NULL, planck = NULL),
              residual = list(power = NULL, gauss = NULL, nonanalytic = NULL))
rm_state(fluid, 300, 100)[["p"]]
```

The output is the pressure in pascals:

```
[1] 249433.9
```

## Models

A model is a list. Its numbers are `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`,
`p_crit`, `rho_crit` and `rho_max`. The part `ideal` is a list with `a1`, `a2`, `c`,
and the matrices `power` (columns `n`, `t`) and `planck` (columns `v`, `theta`).
The part `residual` is a list of the matrices `power` (columns `n`, `d`, `t`, `l`, `gamma`),
`gauss` (columns `n`, `d`, `t`, `eta`, `beta`, `gamma`, `epsilon`) and
`nonanalytic` (columns `n`, `a`, `b`, `beta`, `big_a`, `big_b`, `big_c`, `big_d`).
Use `NULL` for a part with no rows. Ancillary `terms` is a matrix with columns `n` and `t`.

## Errors

When the library rejects an input, the R function stops with an error.
The error has the class `ricemath_error` and a class named after the kind, such as `ricemath_invalid_input`.
The message names the field and the reason. Use `tryCatch` to keep your program running.

```r
result <- tryCatch(rm_state(fluid, -1, 100), error = function(e) conditionMessage(e))
```

## Uncertainty

Some functions accept a measured temperature: `rm_ancillary_pressure`, `rm_ancillary_liquid_density`,
`rm_ancillary_vapor_density`, their `_dt` forms, `rm_surface_tension` and `rm_surface_tension_dt`.
Pass an object of the S3 class `uncertain` as `t`. The package finds the class by its name and uses the
functions `nominal(x)`, `std_dev(x)` and, if your class has it, `covariance(x, y)`. It adds no
dependency. The other arguments stay plain numbers.

Both calls below use the same function. The first call is plain. The second call has an uncertain `t`.

```r
terms <- cbind(n = c(-4, 1.25, 0.75), t = c(1.5, 2.5, 1.75))
rm_ancillary_pressure(terms, 250, 2e6, 200)             # plain number
rm_ancillary_pressure(terms, 250, 2e6, measured_t)      # uncertain number
```

The second call returns an `uncertain` object. Its nominal value has the same bits as the plain result.
The package builds it with the operators of your class, so two results that share one input keep
their correlation when you subtract them. A bad `std_dev` stops with an error of class `ricemath_error`
that names `std_dev`. Near an input limit or a corner the function gives a warning of class
`ricemath_near_limit` and still returns the full result. A batch (a list that holds uncertain numbers)
gives an error.

Plain calls do not change: same signatures, result types, result bits and error messages.

## Functions

Every function name below is the name of the Rust function. In R each name has the prefix `rm_`. Results are numbers, or named vectors.

### alpha0

**R call:** `rm_alpha0(ideal, delta, tau)`

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### alphar

**R call:** `rm_alphar(residual, delta, tau)`

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

**Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### state

**R call:** `rm_state(fluid, t, rho)`

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

**Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### state_derived

**R call:** `rm_state_derived(fluid, t, rho)`

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

**Method:** Calls `state`, then calculates the six response properties from its values.

### density_pt

**R call:** `rm_density_pt(fluid, p, t, phase = 2)`

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

**Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### spinodal_densities

**R call:** `rm_spinodal_densities(fluid, t)`

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

**Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### flash_pt

**R call:** `rm_flash_pt(fluid, p, t)`

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

**Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### critical_point

**R call:** `rm_critical_point(fluid, t0, rho0)`

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### saturation_t

**R call:** `rm_saturation_t(fluid, t, rho_l0, vapor_start)`

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### saturation_p

**R call:** `rm_saturation_p(fluid, p, t0, rho_l0, vapor_start)`

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### ancillary_pressure

**R call:** `rm_ancillary_pressure(terms, t_crit, p_crit, t)`

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical pressure.

### ancillary_liquid_density

**R call:** `rm_ancillary_liquid_density(terms, t_crit, rho_crit, t)`

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales one plus a power sum by critical density.

### ancillary_vapor_density

**R call:** `rm_ancillary_vapor_density(terms, t_crit, rho_crit, t)`

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical density.

### ancillary_pressure_dt

**R call:** `rm_ancillary_pressure_dt(terms, t_crit, p_crit, t)`

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### ancillary_liquid_density_dt

**R call:** `rm_ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)`

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### ancillary_vapor_density_dt

**R call:** `rm_ancillary_vapor_density_dt(terms, t_crit, rho_crit, t)`

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### surface_tension

**R call:** `rm_surface_tension(terms, t_crit, t)`

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Adds powers of the reduced distance below the critical temperature in list order.

### surface_tension_dt

**R call:** `rm_surface_tension_dt(terms, t_crit, t)`

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the power sum with respect to temperature.

### virial_b

**R call:** `rm_virial_b(fluid, t)`

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### virial_c

**R call:** `rm_virial_c(fluid, t)`

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### virial_b_dt

**R call:** `rm_virial_b_dt(fluid, t)`

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### joule_thomson_zero_density

**R call:** `rm_joule_thomson_zero_density(fluid, t)`

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### boyle_temperature

**R call:** `rm_boyle_temperature(fluid, t_lo, t_hi)`

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, power_terms, gauss_terms, nonanalytic_terms, double_exp_terms, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, sinh_cosh_terms, State::to_array, StateDerived::to_array, saturation_t_from_ancillary, saturation_t_from_spinodal, vaporization, saturation_slopes, flash_ph, flash_ps, flash_tq, flash_pq, flash_trho, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, ancillary_temperature, saturation_p_from_ancillary, joule_thomson_inversion_zero_density, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, departure, mixture_alpha_departure

### water_viscosity

**R call:** `rm_water_viscosity(t, rho)`

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_viscosity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 base correlation.

### water_viscosity_enhanced

**R call:** `rm_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref)`

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_viscosity_enhanced(298.15, 998, 0, 0)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 scientific critical enhancement.

### water_conductivity

**R call:** `rm_water_conductivity(t, rho)`

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_conductivity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.607713
```

**Method:** IAPWS R15-11 base correlation.

### water_conductivity_enhanced

**R call:** `rm_water_conductivity_enhanced(t, rho, critical)`

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
critical <- list(cp = 10000, cv = 3000, viscosity = 4e-5, drho_dp = 0, drho_dp_ref = 1e-6)
out <- rm_water_conductivity_enhanced(647.35, 322, critical)
print(signif(out, 6))
```

```
[1] 0.256242
```

**Method:** IAPWS R15-11 scientific critical enhancement.

### melting_pressure

**R call:** `rm_melting_pressure(ice, t)`

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_melting_pressure("Ih", 260)
print(signif(out, 6))
```

```
[1] 138268000
```

**Method:** IAPWS R14-08(2011) melting-pressure equations.

### melting_range

**R call:** `rm_melting_range(ice)`

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Inputs:** ice, one of Ih, III, V, VI, VII.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_melting_range("Ih")
print(signif(unlist(out), 6))
```

```
     lo      hi 
251.165 273.160 
```

**Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### sublimation_pressure

**R call:** `rm_sublimation_pressure(t)`

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Inputs:** t in K, finite, from 50 K to 273.16 K.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_sublimation_pressure(250)
print(signif(out, 6))
```

```
[1] 76.0127
```

**Method:** IAPWS R14-08(2011) Eq. 6.

### saturation_t_from_spinodal

**R call:** `rm_saturation_t_from_spinodal(fluid, t)`

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_saturation_t_from_spinodal(fluid, 242.67)
print(signif(unlist(out), 6))
```

```
          p       rho_l       rho_v  iterations 
157953.0000   9663.4000     82.7164      2.0000 
```

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### vaporization

**R call:** `rm_vaporization(fluid, t, rho_l0, rho_v0)`

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_vaporization(fluid, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          p       rho_l       rho_v  iterations          dh          ds 
157953.0000   9663.4000     82.7164      3.0000  16779.0000     69.1431 
      dp_dt 
  5768.6500 
```

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### saturation_slopes

**R call:** `rm_saturation_slopes(fluid, t, liquid0, vapor0)`

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_saturation_slopes(fluid, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
         vap_sat_p      vap_sat_rho_l      vap_sat_rho_v vap_sat_iterations 
      157953.00000         9663.40000           82.71640            3.00000 
            vap_dh             vap_ds          vap_dp_dt          drho_l_dt 
       16779.00000           69.14310         5768.65000          -15.36520 
         drho_v_dt            dh_l_dt            dh_v_dt            c_sat_l 
           2.80561           86.35310           25.22140           85.75620 
           c_sat_v 
         -44.51860 
```

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### flash_ph

**R call:** `rm_flash_ph(fluid, p, h, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_ph(fluid, 1.2e7, rm_state(fluid, 450, 8000)[["h"]], 300, 700)
print(signif(unlist(out), 6))
```

```
       t      rho  quality 
 449.308 7339.410      NaN 
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_ps

**R call:** `rm_flash_ps(fluid, p, s, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_ps(fluid, 1.2e7, rm_state(fluid, 450, 8000)[["s"]], 300, 700)
print(signif(unlist(out), 6))
```

```
       t      rho  quality 
 441.559 7527.920      NaN 
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_tq

**R call:** `rm_flash_tq(fluid, t, quality, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_tq(fluid, 242.67, 0.5, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          t           p       rho_l       rho_v         rho           u 
   242.6700 157953.0000   9663.4000     82.7164    164.0290  12781.6000 
          h           s 
 13744.5000     36.7331 
```

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### flash_pq

**R call:** `rm_flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_pq(fluid, s[["p"]], 0.5, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          t           p       rho_l       rho_v         rho           u 
   242.6700 157953.0000   9663.4000     82.7164    164.0290  12781.6000 
          h           s 
 13744.5000     36.7331 
```

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### flash_trho

**R call:** `rm_flash_trho(fluid, t, rho, rho_l0, vapor_start)`

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A list with `phase` ("single" or "two_phase"), `quality` (NaN when single), the `state_` fields of `rm_state`, and the `flash_` fields of `rm_flash_tq`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_trho(fluid, 242.67, 0.5 * (s[["rho_l"]] + s[["rho_v"]]), s[["rho_l"]], s[["rho_v"]])
print(out$phase)
print(signif(unlist(out[-1]), 6))
```

```
[1] "vapor"
      quality       state_p       state_z       state_u       state_h 
  8.48712e-03   0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00 
      state_s       state_a       state_g      state_cv      state_cp 
  0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00 
      state_w state_dp_drho   state_dp_dt  state_ln_phi       flash_t 
  0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00   2.42670e+02 
      flash_p   flash_rho_l   flash_rho_v     flash_rho       flash_u 
  1.57953e+05   9.66340e+03   8.27164e+01   4.87306e+03   5.46503e+03 
      flash_h       flash_s 
  5.49744e+03   2.74838e+00 
```

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### joule_thomson_inversion_zero_density

**R call:** `rm_joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)`

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_joule_thomson_inversion_zero_density(fluid, 100, 4000)
print(signif(out, 6))
```

```
[1] 2500.73
```

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### water_viscosity

**R call:** `rm_water_viscosity(t, rho)`

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_viscosity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 base correlation.

### water_viscosity_enhanced

**R call:** `rm_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref)`

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_viscosity_enhanced(298.15, 998, 0, 0)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 scientific critical enhancement.

### water_conductivity

**R call:** `rm_water_conductivity(t, rho)`

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_water_conductivity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.607713
```

**Method:** IAPWS R15-11 base correlation.

### water_conductivity_enhanced

**R call:** `rm_water_conductivity_enhanced(t, rho, critical)`

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
critical <- list(cp = 10000, cv = 3000, viscosity = 4e-5, drho_dp = 0, drho_dp_ref = 1e-6)
out <- rm_water_conductivity_enhanced(647.35, 322, critical)
print(signif(out, 6))
```

```
[1] 0.256242
```

**Method:** IAPWS R15-11 scientific critical enhancement.

### melting_pressure

**R call:** `rm_melting_pressure(ice, t)`

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_melting_pressure("Ih", 260)
print(signif(out, 6))
```

```
[1] 138268000
```

**Method:** IAPWS R14-08(2011) melting-pressure equations.

### melting_range

**R call:** `rm_melting_range(ice)`

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Inputs:** ice, one of Ih, III, V, VI, VII.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_melting_range("Ih")
print(signif(unlist(out), 6))
```

```
     lo      hi 
251.165 273.160 
```

**Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### sublimation_pressure

**R call:** `rm_sublimation_pressure(t)`

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Inputs:** t in K, finite, from 50 K to 273.16 K.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_sublimation_pressure(250)
print(signif(out, 6))
```

```
[1] 76.0127
```

**Method:** IAPWS R14-08(2011) Eq. 6.

### saturation_t_from_spinodal

**R call:** `rm_saturation_t_from_spinodal(fluid, t)`

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_saturation_t_from_spinodal(fluid, 242.67)
print(signif(unlist(out), 6))
```

```
          p       rho_l       rho_v  iterations 
157953.0000   9663.4000     82.7164      2.0000 
```

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### vaporization

**R call:** `rm_vaporization(fluid, t, rho_l0, rho_v0)`

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_vaporization(fluid, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          p       rho_l       rho_v  iterations          dh          ds 
157953.0000   9663.4000     82.7164      3.0000  16779.0000     69.1431 
      dp_dt 
  5768.6500 
```

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### saturation_slopes

**R call:** `rm_saturation_slopes(fluid, t, liquid0, vapor0)`

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_saturation_slopes(fluid, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
         vap_sat_p      vap_sat_rho_l      vap_sat_rho_v vap_sat_iterations 
      157953.00000         9663.40000           82.71640            3.00000 
            vap_dh             vap_ds          vap_dp_dt          drho_l_dt 
       16779.00000           69.14310         5768.65000          -15.36520 
         drho_v_dt            dh_l_dt            dh_v_dt            c_sat_l 
           2.80561           86.35310           25.22140           85.75620 
           c_sat_v 
         -44.51860 
```

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### flash_ph

**R call:** `rm_flash_ph(fluid, p, h, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_ph(fluid, 1.2e7, rm_state(fluid, 450, 8000)[["h"]], 300, 700)
print(signif(unlist(out), 6))
```

```
       t      rho  quality 
 449.308 7339.410      NaN 
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_ps

**R call:** `rm_flash_ps(fluid, p, s, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_ps(fluid, 1.2e7, rm_state(fluid, 450, 8000)[["s"]], 300, 700)
print(signif(unlist(out), 6))
```

```
       t      rho  quality 
 441.559 7527.920      NaN 
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_tq

**R call:** `rm_flash_tq(fluid, t, quality, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_tq(fluid, 242.67, 0.5, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          t           p       rho_l       rho_v         rho           u 
   242.6700 157953.0000   9663.4000     82.7164    164.0290  12781.6000 
          h           s 
 13744.5000     36.7331 
```

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### flash_pq

**R call:** `rm_flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_pq(fluid, s[["p"]], 0.5, 242.67, s[["rho_l"]], s[["rho_v"]])
print(signif(unlist(out), 6))
```

```
          t           p       rho_l       rho_v         rho           u 
   242.6700 157953.0000   9663.4000     82.7164    164.0290  12781.6000 
          h           s 
 13744.5000     36.7331 
```

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### flash_trho

**R call:** `rm_flash_trho(fluid, t, rho, rho_l0, vapor_start)`

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A list with `phase` ("single" or "two_phase"), `quality` (NaN when single), the `state_` fields of `rm_state`, and the `flash_` fields of `rm_flash_tq`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_flash_trho(fluid, 242.67, 0.5 * (s[["rho_l"]] + s[["rho_v"]]), s[["rho_l"]], s[["rho_v"]])
print(out$phase)
print(signif(unlist(out[-1]), 6))
```

```
[1] "two_phase"
      quality       state_p       state_z       state_u       state_h 
  8.48712e-03   0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00 
      state_s       state_a       state_g      state_cv      state_cp 
  0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00 
      state_w state_dp_drho   state_dp_dt  state_ln_phi       flash_t 
  0.00000e+00   0.00000e+00   0.00000e+00   0.00000e+00   2.42670e+02 
      flash_p   flash_rho_l   flash_rho_v     flash_rho       flash_u 
  1.57953e+05   9.66340e+03   8.27164e+01   4.87306e+03   5.46503e+03 
      flash_h       flash_s 
  5.49744e+03   2.74838e+00 
```

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### joule_thomson_inversion_zero_density

**R call:** `rm_joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)`

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Example:** With the made-up `fluid` of the [Example](#example) page section replaced by the fluid below, and `s` the saturation state at 242.67 K from `rm_saturation_t_from_spinodal`:

```r
out <- rm_joule_thomson_inversion_zero_density(fluid, 100, 4000)
print(signif(out, 6))
```

```
[1] 2500.73
```

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

**Not yet offered in R:** these functions of the C library need arrays of terms or mixture records, and the R glue does not marshal them yet: `ancillary_temperature`, `departure`, `double_exp_terms`, `gauss_terms`, `mixture_alpha`, `mixture_alpha_departure`, `nonanalytic_terms`, `power_terms`, `reducing_gerg`, `reducing_lj`, `saturation_p_from_ancillary`, `saturation_t_from_ancillary`, `sinh_cosh_terms`. Use `rm_alphar` for the sums of terms.

### water_viscosity

**R call:** `rm_water_viscosity(t, rho)`

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_water_viscosity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 base correlation.

### water_viscosity_enhanced

**R call:** `rm_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref)`

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_water_viscosity_enhanced(298.15, 998, 0, 0)
print(signif(out, 6))
```

```
[1] 0.000889735
```

**Method:** IAPWS R12-08 scientific critical enhancement.

### water_conductivity

**R call:** `rm_water_conductivity(t, rho)`

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_water_conductivity(298.15, 998)
print(signif(out, 6))
```

```
[1] 0.607713
```

**Method:** IAPWS R15-11 base correlation.

### water_conductivity_enhanced

**R call:** `rm_water_conductivity_enhanced(t, rho, critical)`

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
critical <- list(cp = 10000, cv = 3000, viscosity = 4e-5, drho_dp = 0, drho_dp_ref = 1e-6)
out <- rm_water_conductivity_enhanced(647.35, 322, critical)
print(signif(out, 6))
```

```
[1] 0.256242
```

**Method:** IAPWS R15-11 scientific critical enhancement.

### melting_pressure

**R call:** `rm_melting_pressure(ice, t)`

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_melting_pressure("Ih", 260)
print(signif(out, 6))
```

```
[1] 138268000
```

**Method:** IAPWS R14-08(2011) melting-pressure equations.

### melting_range

**R call:** `rm_melting_range(ice)`

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Inputs:** ice, one of Ih, III, V, VI, VII.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_melting_range("Ih")
print(signif(unlist(out), 6))
```

```
     lo      hi 
251.165 273.160 
```

**Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### sublimation_pressure

**R call:** `rm_sublimation_pressure(t)`

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Inputs:** t in K, finite, from 50 K to 273.16 K.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Example:** (ice forms are named `Ih`, `III`, `V`, `VI` and `VII`; `t` is in K)

```r
out <- rm_sublimation_pressure(250)
print(signif(out, 6))
```

```
[1] 76.0127
```

**Method:** IAPWS R14-08(2011) Eq. 6.

**Not yet offered in R:** these functions of the C library need arrays of terms or mixture records, and the R glue does not marshal them yet: `ancillary_temperature`, `departure`, `double_exp_terms`, `gauss_terms`, `mixture_alpha`, `mixture_alpha_departure`, `nonanalytic_terms`, `power_terms`, `reducing_gerg`, `reducing_lj`, `saturation_p_from_ancillary`, `saturation_t_from_ancillary`, `sinh_cosh_terms`. Use `rm_alphar` for the sums of terms.

## Release notes

### 0.1.2 — R 2026-12-16

- New R package. It calls the C library and has the functions listed on this page.
- No change to the results of the library.

The source folder is at [github.com/ricemath/ricemath-helmholtz/tree/main/r](https://github.com/ricemath/ricemath-helmholtz/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
