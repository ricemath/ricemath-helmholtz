# ricemathhelmholtz for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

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
Double-exponential `terms` has columns `n`, `d`, `t`, `ld`, `gd`, `lt`, `gt`; sinh/cosh matrices have columns `v`, `theta`; GERG `gerg` matrices have columns `n`, `d`, `t`, `eta`, `epsilon`, `beta`, `gamma`.
For mixtures, `pure` is a matrix with columns `t_c` and `rho_c`, GERG `pairs` has columns `beta_t`, `gamma_t`, `beta_v`, `gamma_v`, Lemmon-Jacobsen `pairs` has columns `zeta_t`, `zeta_v`, each component is `list(critical = c(t_c, rho_c), ideal = ..., residual = ...)`, and each departure pair is `list(f = ..., power = ..., gerg = ...)`.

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

The six water functions `rm_water_viscosity`, `rm_water_viscosity_enhanced`, `rm_water_conductivity`,
`rm_water_conductivity_enhanced`, `rm_melting_pressure` and `rm_sublimation_pressure` take an uncertain `t` the same way.
Their other arguments stay plain numbers.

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

### power_terms

**R call:** `rm_power_terms(terms, delta, tau)`

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a numeric matrix with columns `n`, `d`, `t`, `l`, `gamma` (or `NULL` for no rows); `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A named numeric vector (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) without units. `NULL` gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Example:**

```r
terms <- matrix(c(0.5, 1, 0.25, 0, 0), nrow = 1)
print(signif(rm_power_terms(terms, 0.5, 2)[["a"]], 6))
```

```
[1] 0.297302
```

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### gauss_terms

**R call:** `rm_gauss_terms(terms, delta, tau)`

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a numeric matrix with columns `n`, `d`, `t`, `eta`, `beta`, `gamma`, `epsilon` (or `NULL` for no rows); `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A named numeric vector (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) without units. `NULL` gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Example:**

```r
terms <- matrix(c(0.3, 3, 0, 0.5, 0, 1, 2), nrow = 1)
print(signif(rm_gauss_terms(terms, 0.5, 1)[["a"]], 6))
```

```
[1] 0.0121745
```

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### nonanalytic_terms

**R call:** `rm_nonanalytic_terms(terms, delta, tau)`

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a numeric matrix with columns `n`, `a`, `b`, `beta`, `big_a`, `big_b`, `big_c`, `big_d` (or `NULL` for no rows); `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A named numeric vector (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) without units. `NULL` gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

**Example:**

```r
terms <- matrix(c(-0.01, 3.5, 0.9, 0.3, 0.3, 0.2, 30, 600), nrow = 1)
print(signif(rm_nonanalytic_terms(terms, 0.5, 1.2)[["a"]], 6))
```

```
[1] -4.51973e-18
```

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### double_exp_terms

**R call:** `rm_double_exp_terms(terms, delta, tau)`

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a numeric matrix with columns `n`, `d`, `t`, `ld`, `gd`, `lt`, `gt` (or `NULL` for no rows); `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A named numeric vector (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) without units. `NULL` gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Example:**

```r
terms <- matrix(c(0.75, 1, -0.5, 1, 0.5, 1, 0.25), nrow = 1)
print(signif(rm_double_exp_terms(terms, 0.5, 1)[["a"]], 6))
```

```
[1] 0.227449
```

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### sinh_cosh_terms

**R call:** `rm_sinh_cosh_terms(sinh, cosh, tau)`

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Inputs:** `sinh`, `cosh`: numeric matrices with columns `v`, `theta` (or `NULL` for no rows); `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A named numeric vector (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) without units. Density derivatives are zero; `NULL` inputs give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Example:**

```r
s <- matrix(c(1.5, 0.5), nrow = 1)
cc <- matrix(c(0.75, 0.5), nrow = 1)
print(signif(rm_sinh_cosh_terms(s, cc, 1)[["a"]], 6))
```

```
[1] -1.06782
```

**Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### ancillary_temperature

**R call:** `rm_ancillary_temperature(terms, t_crit, p_crit, t_min, p)`

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

**Example:**

```r
terms <- matrix(c(-4, 1), nrow = 1)
p <- rm_ancillary_pressure(terms, 400, 1e6, 300)
print(signif(rm_ancillary_temperature(terms, 400, 1e6, 200, p), 6))
```

```
[1] 300
```

**Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### saturation_t_from_ancillary

**R call:** `rm_saturation_t_from_ancillary(fluid, liquid, vapor, t)`

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: ancillary fit matrices (`n`, `t`); `t`: temperature in K below the critical temperature.

**Result:** A named numeric vector with `p` in Pa, `rho_l` and `rho_v` in mol/m³, and `iterations`.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
liq <- rbind(c(1.8, 0.35), c(0.8, 0.8), c(-0.3, 2))
vap <- rbind(c(-2.5, 0.38), c(-6, 1.2), c(-15, 3))
print(signif(rm_saturation_t_from_ancillary(f, liq, vap, 300)[["p"]], 6))
```

```
[1] 784101
```

**Method:** Evaluates both density fits, then runs `saturation_t`.

### saturation_p_from_ancillary

**R call:** `rm_saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p)`

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary fit matrices (`n`, `t`); `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa.

**Result:** A named numeric vector with `t` in K, `rho_l` and `rho_v` in mol/m³, and `iterations`.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
pres <- rbind(c(-6, 1), c(1.5, 1.5), c(-1.2, 2.5), c(-3, 5))
liq <- rbind(c(1, 0.35), c(0.45, 0.8), c(-0.17, 2))
vap <- rbind(c(-2.5, 0.38), c(-6, 1.2), c(-15, 3))
print(signif(rm_saturation_p_from_ancillary(f, pres, liq, vap, 150, 1e6)[["t"]], 6))
```

```
[1] 311.082
```

**Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### saturation_t_from_spinodal

**R call:** `rm_saturation_t_from_spinodal(fluid, t)`

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** A named numeric vector with `p` in Pa, `rho_l` and `rho_v` in mol/m³, and `iterations`.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
print(signif(rm_saturation_t_from_spinodal(f, 300)[["p"]], 6))
```

```
[1] 784101
```

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### vaporization

**R call:** `rm_vaporization(fluid, t, rho_l0, rho_v0)`

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`, `rho_v0`: starting liquid and vapor densities in mol/m³ with `0 < rho_v0 < rho_l0`.

**Result:** A named numeric vector with `p`, `rho_l`, `rho_v`, `iterations`, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
s <- rm_saturation_t_from_spinodal(f, 300)
print(signif(rm_vaporization(f, 300, s[["rho_l"]], s[["rho_v"]])[["dh"]], 6))
```

```
[1] 13594.9
```

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### saturation_slopes

**R call:** `rm_saturation_slopes(fluid, t, liquid0, vapor0)`

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³.

**Result:** A named numeric vector with vaporization values, `drho_l_dt`, `drho_v_dt` in mol/(m³ K), and `dh_l_dt`, `dh_v_dt`, `c_sat_l`, `c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
s <- rm_saturation_t_from_spinodal(f, 300)
print(signif(rm_saturation_slopes(f, 300, s[["rho_l"]], s[["rho_v"]])[["c_sat_l"]], 6))
```

```
[1] 71.613
```

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### flash_ph

**R call:** `rm_flash_ph(fluid, p, h, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A named numeric vector with `t` in K, `rho` in mol/m³, and `quality` (`NaN` for a single phase).

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
st <- rm_state(f, 450, 100)
print(signif(rm_flash_ph(f, st[["p"]], st[["h"]], 300, 600)[["t"]], 6))
```

```
[1] 450
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_ps

**R call:** `rm_flash_ps(fluid, p, s, t_lo, t_hi)`

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K); `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A named numeric vector with `t` in K, `rho` in mol/m³, and `quality` (`NaN` for a single phase).

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
st <- rm_state(f, 450, 100)
print(signif(rm_flash_ps(f, st[["p"]], st[["s"]], 300, 600)[["t"]], 6))
```

```
[1] 450
```

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_tq

**R call:** `rm_flash_tq(fluid, t, quality, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1; `rho_l0`, `vapor_start`: starting densities in mol/m³ with `0 < vapor_start < rho_l0`.

**Result:** A named numeric vector with `t` in K, `p` in Pa, `rho_l`, `rho_v`, `rho` in mol/m³, `u`, `h` in J/mol, and `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
s <- rm_saturation_t_from_spinodal(f, 300)
print(signif(rm_flash_tq(f, 300, 0.5, s[["rho_l"]], s[["rho_v"]])[["p"]], 6))
```

```
[1] 784101
```

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### flash_pq

**R call:** `rm_flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)`

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `quality`: finite vapor mole fraction from 0 to 1; `t0`: start temperature in K; `rho_l0`, `vapor_start`: starting densities in mol/m³ with `0 < vapor_start < rho_l0`.

**Result:** A named numeric vector with `t` in K, `p` in Pa, `rho_l`, `rho_v`, `rho` in mol/m³, `u`, `h` in J/mol, and `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
s <- rm_saturation_t_from_spinodal(f, 300)
print(signif(rm_flash_pq(f, s[["p"]], 0.5, 300, s[["rho_l"]], s[["rho_v"]])[["t"]], 6))
```

```
[1] 300
```

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### flash_trho

**R call:** `rm_flash_trho(fluid, t, rho, rho_l0, vapor_start)`

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`, `vapor_start`: starting densities in mol/m³ with `0 < vapor_start < rho_l0`.

**Result:** A named list with `phase` (`"single"` or `"two_phase"`), `quality` (`NaN` for single phase), `state_*` fields and `flash_*` fields.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
s <- rm_saturation_t_from_spinodal(f, 300)
print(rm_flash_trho(f, 300, 0.5 * (s[["rho_l"]] + s[["rho_v"]]), s[["rho_l"]], s[["rho_v"]])$phase)
```

```
[1] "two_phase"
```

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### joule_thomson_inversion_zero_density

**R call:** `rm_joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)`

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Example:**

```r
f <- list(t_red = 400, rho_red = 5000, r = 8.314462661743164, molar_mass = 0.05,
          t_crit = 404.45330810546875, p_crit = 5036424.5, rho_crit = 5178.60400390625, rho_max = 30000,
          ideal = list(a1 = -3, a2 = 4.5, c = 2.5, power = NULL,
                       planck = rbind(c(1.2, 1.8), c(0.6, 4.7))),
          residual = list(power = rbind(c(0.35, 1, 0.25, 0, 0), c(-1.73, 1, 1.5, 0, 0),
                                        c(0.48, 2, 1, 0, 0), c(-0.0993, 3, 0, 0, 0),
                                        c(0.001, 8, 0, 0, 0), c(-0.04, 2, 2, 1, 1),
                                        c(0.015, 3, 3, 2, 1), c(-0.002, 1, 4, 3, 1.3)),
                          gauss = NULL, nonanalytic = NULL))
print(signif(rm_joule_thomson_inversion_zero_density(f, 200, 3000), 6))
```

```
[1] 2500.78
```

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### reducing_gerg

**R call:** `rm_reducing_gerg(x, pure, pairs)`

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: numeric matrix with columns `t_c` (K) and `rho_c` (mol/m³), one row per component; `pairs`: numeric matrix with columns `beta_t`, `gamma_t`, `beta_v`, `gamma_v`, one row per upper-triangle pair.

**Result:** A list with `t_r` (K), `rho_r` (mol/m³), `dt_dx` and `drho_dx`.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Example:**

```r
pure <- rbind(c(200, 8000), c(300, 5000))
pairs <- matrix(c(1.25, 0.875, 0.75, 1.125), nrow = 1)
r <- rm_reducing_gerg(c(0.25, 0.75), pure, pairs)
print(signif(c(t_r = r$t_r, rho_r = r$rho_r), 6))
```

```
     t_r    rho_r 
 269.331 5649.610 
```

**Method:** Adds the pure-component parts and the GERG-2008 pair parts, written from recall and not checked against the paper.

### reducing_lj

**R call:** `rm_reducing_lj(x, pure, pairs)`

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: numeric matrix with columns `t_c` (K) and `rho_c` (mol/m³), one row per component; `pairs`: numeric matrix with columns `zeta_t` (K) and `zeta_v` (m³/mol), one row per upper-triangle pair.

**Result:** A list with `t_r` (K), `rho_r` (mol/m³), `dt_dx` and `drho_dx`.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Example:**

```r
pure <- rbind(c(200, 8000), c(300, 5000))
pairs <- matrix(c(-12.5, 2^-16), nrow = 1)
r <- rm_reducing_lj(c(0.25, 0.75), pure, pairs)
print(signif(c(t_r = r$t_r, rho_r = r$rho_r), 6))
```

```
     t_r    rho_r 
 272.656 5431.510 
```

**Method:** Adds mole-fraction averages and a product term for each pair, written from recall and not checked against the papers.

### mixture_alpha

**R call:** `rm_mixture_alpha(x, components, reducing, delta, tau)`

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Inputs:** `x`: mole fractions; `components`: list of components, each `list(critical = c(t_c, rho_c), ideal = ..., residual = ...)`; `reducing`: named vector or list with `t_r` and `rho_r`; `delta`, `tau`: finite positive reduced density and inverse temperature.

**Result:** A list with `ideal`, `residual` (each a named 6-element vector), `ideal_dx` and `residual_dx`.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Example:**

```r
c1 <- list(critical = c(200, 8000),
           ideal = list(a1 = 0.5, a2 = -0.25, c = 2.5, power = NULL, planck = NULL),
           residual = list(power = matrix(c(0.5, 1, 0.5, 0, 0), nrow = 1), gauss = NULL, nonanalytic = NULL))
c2 <- list(critical = c(300, 5000),
           ideal = list(a1 = -1, a2 = 0.5, c = 3, power = NULL, planck = NULL),
           residual = list(power = matrix(c(-0.75, 1, 0.5, 0, 0), nrow = 1), gauss = NULL, nonanalytic = NULL))
m <- rm_mixture_alpha(c(0.25, 0.75), list(c1, c2), c(t_r = 320, rho_r = 5120), 0.5, 1.25)
print(signif(c(ideal = m$ideal[["a"]], residual = m$residual[["a"]]), 6))
```

```
   ideal residual 
-1.38107 -0.24457 
```

**Method:** Adds each component's energy weighted by its mole fraction, plus the ideal mixing term.

### departure

**R call:** `rm_departure(x, pairs, delta, tau)`

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: list of departure pairs, each `list(f = ..., power = ..., gerg = ...)`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A list with `departure` (a named 6-element vector) and `dx` (rates of change with each mole fraction).

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Example:**

```r
pairs <- list(list(f = 0.75, power = matrix(c(0.5, 1, 0.5, 0, 0), nrow = 1), gerg = NULL))
d <- rm_departure(c(0.25, 0.75), pairs, 1.25, 0.875)
print(signif(d$departure[["a"]], 6))
```

```
[1] 0.0822142
```

**Method:** Adds, for each pair, the two mole fractions times the factor times the pair's terms, written from recall and not checked against the paper.

### mixture_alpha_departure

**R call:** `rm_mixture_alpha_departure(x, components, reducing, delta, tau, pairs)`

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`.

**Result:** A list with `ideal`, `residual` (each a named 6-element vector), `ideal_dx` and `residual_dx`.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Example:**

```r
c1 <- list(critical = c(200, 8000),
           ideal = list(a1 = 0.5, a2 = -0.25, c = 2.5, power = NULL, planck = NULL),
           residual = list(power = matrix(c(0.5, 1, 0.5, 0, 0), nrow = 1), gauss = NULL, nonanalytic = NULL))
c2 <- list(critical = c(300, 5000),
           ideal = list(a1 = -1, a2 = 0.5, c = 3, power = NULL, planck = NULL),
           residual = list(power = matrix(c(-0.75, 1, 0.5, 0, 0), nrow = 1), gauss = NULL, nonanalytic = NULL))
pairs <- list(list(f = 0.75, power = matrix(c(0.5, 1, 0.5, 0, 0), nrow = 1), gerg = NULL))
m <- rm_mixture_alpha_departure(c(0.25, 0.75), list(c1, c2), c(t_r = 320, rho_r = 5120), 0.5, 1.25, pairs)
print(signif(m$residual[["a"]], 6))
```

```
[1] -0.205264
```

**Method:** Works out `mixture_alpha`, then adds the departure energy to the residual part.

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite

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

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

### 0.1.2 — R 2026-12-16

- New R package. It calls the C library and has the functions listed on this page.
- No change to the results of the library.

The source folder is at [github.com/ricemath/ricemath-helmholtz/tree/main/r](https://github.com/ricemath/ricemath-helmholtz/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
