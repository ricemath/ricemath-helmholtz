# ricemath-helmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works out how one liquid or gas behaves.
You give it a <abbr title="Model: numbers and rules that describe a substance.">model</abbr> of the substance, and it gives back numbers such as pressure and boiling conditions.
The library includes no data for real substances.

**What you can do with it:**

- Find the pressure of gas in a closed tank from its temperature and density with [`state`](#state).
- Find the density at a known pressure and temperature with [`density_pt`](#density_pt).
- Find the boiling pressure at a given temperature with [`saturation_t`](#saturation_t).
- Find the boiling temperature at a given pressure with [`saturation_p`](#saturation_p).
- Find the liquid and vapor amounts after a heater adds energy with [`flash_ph`](#flash_ph).
- Estimate the surface tension of a liquid with [`surface_tension`](#surface_tension).
- Check the inputs of a model before you use it with [`Fluid::check`](#fluidcheck).

**Who uses it:**

- Process engineers size heaters and coolers, so they need energy and phase results.
- Refrigeration designers pick working fluids, so they need boiling pressures at set temperatures.
- Thermodynamics students test a model against a textbook, so they need derivatives and clear error kinds.
- Software developers embed these calculations in tools, so they need one small library with no dependency except `libm`.

**Main topics:**

- [Equation of state](https://en.wikipedia.org/wiki/Equation_of_state): a rule that links temperature, pressure and density.
- [Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy): one energy function from which the other properties follow by slopes.
- [Phase transition](https://en.wikipedia.org/wiki/Phase_transition): the change between liquid and vapor, which the boiling functions find.
- [Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)): the end of the boiling line, found by `critical_point`.
- [Virial expansion](https://en.wikipedia.org/wiki/Virial_expansion): the first corrections to ideal-gas behavior, used by the low-density functions.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): the solver step that most root searches use.
- [Surface tension](https://en.wikipedia.org/wiki/Surface_tension): the force per length at a liquid surface, found from fitted terms.

**Worked example:**
Take a model with no residual terms, so it acts as an <abbr title="Ideal gas: a model gas with no interactions between molecules.">ideal gas</abbr>, and set `r` to 8.314462618 J/(mol K).
Call `state` with `t` = 300 K and `rho` = 1000 mol/m³.
The pressure `p` is `rho * r * t`, which is 2 494 338.7854 Pa, or about 2.494 MPa, and `z` is 1.
A test in `tests/docs_overview.rs` runs this call and checks both values.

Use a model whose range covers your conditions.
Words such as <abbr title="Density: the amount of substance per unit of space, in mol/m³ here.">density</abbr>, <abbr title="Pressure: force per unit of area, in pascals (Pa) here.">pressure</abbr> and <abbr title="Flash: a calculation that finds the state and, where supported, the liquid and vapor amounts.">flash</abbr> are explained in the next section.

![Pressure against density at fixed temperature: a wave below the critical temperature, a flat point at it. Illustration, not to scale.](../images/pressure-density.svg)

*Pressure against density: illustration, not to scale.*

## Words to know

- **Fluid:** a liquid or a gas made of one substance here.
- **Model:** numbers and rules that describe a substance.
- **Coefficient:** a number that sets part of a model.
- **Term:** one contribution to a sum in a model.
- **[Equation of state](https://en.wikipedia.org/wiki/Equation_of_state):** a model that links temperature, pressure and density.
- **[Mole (mol)](https://en.wikipedia.org/wiki/Mole_(unit)):** a unit that counts a fixed large number of molecules.
- **[Molar](https://en.wikipedia.org/wiki/Amount_of_substance):** measured per mole, rather than per kilogram.
- **[Density](https://en.wikipedia.org/wiki/Density):** the amount of substance per unit of space, in mol/m³ here.
- **[Temperature](https://en.wikipedia.org/wiki/Temperature):** how hot a substance is, in kelvin (K) here.
- **[Pressure](https://en.wikipedia.org/wiki/Pressure):** force per unit of area, in pascals (Pa) here.
- **Energy:** the capacity to transfer heat or do work, in joules (J).
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** stored energy plus the energy associated with pressure and volume, in J/mol here.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how energy is spread, in J/(mol K) here.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity):** heat needed for a unit rise in temperature, in J/(mol K) here.
- **[Helmholtz energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy):** energy available to do work at fixed temperature and volume.
- **[Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy):** energy available to do work at fixed temperature and pressure.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a model gas with no interactions between molecules.
- **Residual:** the part of a model that adds the effects of molecular interactions.
- **Reduced:** divided by a reference value so that the result has no unit.
- **[Derivative or slope](https://en.wikipedia.org/wiki/Derivative):** the rate at which one value changes as an input changes.
- **[Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative):** a derivative with other inputs held fixed.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(matter)):** a form of matter, such as liquid or vapor.
- **Saturation or coexistence:** conditions where liquid and vapor can remain together in balance.
- **[Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)):** the temperature and pressure where the liquid and vapor become indistinguishable.
- **Supercritical:** above both the model's critical temperature and pressure in the phase labels here.
- **Stable:** the available state with the lowest Gibbs energy; mechanical stability alone means pressure rises with density.
- **Flash:** a calculation that finds the state and, where supported, the liquid and vapor amounts.
- **Quality:** the fraction of moles in the vapor phase, from zero for liquid to one for vapor.
- **Ancillary fit:** a short model fitted to data, often used to start a more detailed calculation.
- **[Virial coefficient](https://en.wikipedia.org/wiki/Virial_expansion):** a correction to ideal-gas behavior at low density.
- **[Boyle temperature](https://en.wikipedia.org/wiki/Boyle_temperature):** a temperature where the first low-density correction is zero.
- **[Joule-Thomson coefficient](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect):** the temperature response to a pressure change at fixed enthalpy.
- **[Compressibility](https://en.wikipedia.org/wiki/Compressibility):** how much density changes with pressure.
- **[Thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion):** how much volume changes with temperature.
- **[Fugacity coefficient](https://en.wikipedia.org/wiki/Fugacity):** a measure of departure from ideal-gas behavior used in phase balance.
- **[Surface tension](https://en.wikipedia.org/wiki/Surface_tension):** force per length at a liquid surface, in newtons per metre (N/m).
- **[Spinodal](https://en.wikipedia.org/wiki/Spinodal):** a density where a uniform state's pressure slope reaches zero.
- **Gaussian:** a bell-shaped contribution to a model.
- **Non-analytic:** a contribution designed for the sharp behavior near a critical point.
- **Planck-Einstein term:** a model contribution that describes molecular energy modes.
- **[Hyperbolic sine and cosine](https://en.wikipedia.org/wiki/Hyperbolic_functions):** two mathematical functions used in some ideal-gas models.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm):** the inverse of raising a fixed base to a power; natural logarithms use the base e.
- **[Exponential](https://en.wikipedia.org/wiki/Exponential_function):** the function that raises e to a power.
- **Finite:** neither infinite nor NaN, which means “not a number.”
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number stored with limited precision; Rust uses `f32` for 32 bits and `f64` for 64 bits.
- **Bracket:** two limits that contain a solution with opposite signs of the error at the limits, or a solution at a limit.
- **Converge:** approach a solution closely enough to meet the solver's stop rule.
- **[Newton method](https://en.wikipedia.org/wiki/Newton%27s_method):** improve an estimate with the local slope of the error.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** repeatedly halve a bracket to locate a solution.

## How the parts fit together

The picture shows the usual order.
The bullets say the same in words.

![Four boxes from left to right: check the fluid, find the state, find phase balance, run a flash. Illustration, not to scale.](../images/call-order.svg)

*Usual call order: illustration, not to scale.*

- **Fluid and derivative sets** ([`Fluid::check`](#fluidcheck), [`Ideal::check`](#idealcheck), [`Residual::check`](#residualcheck), [`Derivs::zero`](#derivszero)): start here. A checked fluid feeds every group below.
- **Energy models** ([`alpha0`](#alpha0), [`alphar`](#alphar), [`power_terms`](#power_terms)): the ideal part and the residual part each give a `Derivs`, and `state` adds them. Mixtures use [`mixture_alpha`](#mixture_alpha) in the same way.
- **Properties at known conditions** ([`state`](#state), [`state_derived`](#state_derived), [`density_pt`](#density_pt), [`flash_pt`](#flash_pt)): call `state` when you know temperature and density. Call `density_pt` first when you know pressure and temperature, then pass its density to `state`. `flash_pt` does both and also names the phase.
- **Boiling and phase balance** ([`critical_point`](#critical_point), [`saturation_t`](#saturation_t), [`saturation_p`](#saturation_p), [`flash_ph`](#flash_ph), [`flash_tq`](#flash_tq)): get start densities from [`spinodal_densities`](#spinodal_densities) or from an ancillary fit. Pass them to `saturation_t` for a known temperature, or to `saturation_p` for a known pressure. The flash functions use these results.
- **Fitted boiling and surface properties** ([`ancillary_pressure`](#ancillary_pressure), [`ancillary_liquid_density`](#ancillary_liquid_density), [`surface_tension`](#surface_tension)): these cheap fits can stand alone, or they can give start values to the group above. The batch functions repeat one fit over many temperatures.
- **Gas behavior at low density** ([`virial_b`](#virial_b), [`boyle_temperature`](#boyle_temperature), [`joule_thomson_zero_density`](#joule_thomson_zero_density)): these need only a checked fluid and a temperature.
- **Number operations** ([`Float::sqrt`](#floatsqrt) and its relatives): the other groups use these on `f32` or `f64`.
- **Alternatives:** use `saturation_t` or `saturation_p` for an exact boiling point, and use an ancillary fit when a rough value is enough.

## Shared input rules

All physical quantities use molar SI units, as listed below.
All numbers must be finite unless a method explicitly accepts any value.
A successful input check does not prove that a model is accurate for a real substance.
Check the model's physical range yourself.

A `fluid` input has eight positive finite constants:
`t_red` and `t_crit` in K; `rho_red`, `rho_crit` and `rho_max` in mol/m³;
`p_crit` in Pa; `r` in J/(mol K); and `molar_mass` in kg/mol.
The reference values are `t_red` and `rho_red`.
The critical values are `t_crit`, `p_crit` and `rho_crit`.
The density search limit `rho_max` must exceed `rho_crit`.
Its ideal and residual coefficients must pass the checks below.

Ideal coefficients have no units.
The fields `a1`, `a2`, `c`, power `n` and power `t` must be finite.
Each Planck-Einstein coefficient `v` must be finite; each `theta` must be finite and positive.

Residual coefficients have no units.
Power terms require finite `n` and `t`, integer `d` from 1 to 64, and integer `l` from 0 to 64.
When `l` is positive, `gamma` must be finite and positive; otherwise it is unused.
Gaussian terms require finite fields, integer `d` from 1 to 64, and non-negative `eta` and `beta`.
Non-analytic terms require finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`,
and positive `big_a`, `big_b`, `big_c` and `big_d`.

Reduced inputs have no units.
`delta` is density divided by `rho_red`.
`tau` is `t_red` divided by temperature; it must be finite and positive.
`Derivs` stores six values without units: energy, two first derivatives and three second derivatives.
Their order is `a, a_d, a_t, a_dd, a_dt, a_tt`; `d` means delta and `t` means tau.

Ancillary terms require finite `n` and a finite positive exponent named `t`.
This exponent is not temperature.
Coefficients are dimensionless for pressure and density fits; surface-tension `n` is in N/m.
An empty list of terms is allowed.

Fallible functions return a Rust `Result`.
`InvalidInput` names the first invalid argument or field.
`NoValue` means a required finite value or acceptable state cannot be found.
`NoConvergence` means a solver did not meet its stop rule.
The sections below also describe errors from called functions.

## Fluid data and derivative sets

### Ideal::check

**In plain words:** Checks whether your ideal-gas model has valid numbers. Use this before you use a new set of coefficients.

**Inputs:** `self`: ideal coefficients without units, with the shared ideal input rules.

**Result:** `Ok(())` if every field passes.

**It fails when:** A field breaks the ideal rules; returns `InvalidInput` with its name.

**Method:** Checks constants, then power terms, then Planck-Einstein terms in list order.

### Residual::check

**In plain words:** Checks whether your model for molecular interactions has valid numbers. Use this to catch bad coefficients before a calculation.

**Inputs:** `self`: residual coefficients without units, with the shared residual input rules.

**Result:** `Ok(())` if every field passes.

**It fails when:** A field breaks the residual rules; returns `InvalidInput` with its name.

**Method:** Checks power, Gaussian and non-analytic terms in that order.

### Fluid::check

**In plain words:** Checks all of the data that you supply for a substance. Use this when you load a new model.

**Inputs:** `self`: the fluid constants and coefficients under the shared input rules.

**Result:** `Ok(())` if the model passes the mathematical checks.

**It fails when:** A constant is not finite and positive, `rho_max <= rho_crit`, or a coefficient fails its check; returns `InvalidInput`.

**Method:** Checks the eight constants, the density limit, the ideal part and the residual part in that order.

### Derivs::zero

**In plain words:** Makes an empty set of energy contributions. Use it as a starting point when you add model terms.

**Inputs:** None; choose `f32` or `f64` as the number type.

**Result:** A `Derivs` with six zeros, without units.

**It fails when:** Never; this method does not return an error.

**Method:** Sets each field to zero.

### Derivs::plus

**In plain words:** Combines two contributions to energy and its rates of change. Use it when both contributions describe the same conditions.

**Inputs:** `self`, `other`: derivative sets without units; any stored values are accepted.

**Result:** A `Derivs` with corresponding fields added.

**It fails when:** It returns no error; NaN and overflow pass into the result.

**Method:** Adds each pair of corresponding fields.

### Derivs::to_array

**In plain words:** Puts the six energy values into a fixed list. Use it to pass them to code that reads values in order.

**Inputs:** `self`: a derivative set without units; any stored values are accepted.

**Result:** Six numbers in `a, a_d, a_t, a_dd, a_dt, a_tt` order, without units.

**It fails when:** Never; values are copied without checks.

**Method:** Copies fields in the stated order.

## Energy models

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

**Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### power_terms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### gauss_terms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### nonanalytic_terms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### double_exp_terms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### gerg_terms

**In plain words:** Finds the contribution of one special kind of bell-shaped term to energy and its rates of change. Use it when your model has terms of this kind.

**Inputs:** `terms`: a list with no units; finite `n, t, epsilon, gamma`, integer `d` from 1 to 64, and finite `eta, beta` >= 0; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each GERG-2008 exponential-Gaussian term and its derivatives, then adds them in list order.

### reducing_gerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds the pure-component parts and the GERG-2008 pair parts, written from recall and not checked against the paper.

### reducing_lj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds mole-fraction averages and a product term for each pair, written from recall and not checked against the papers.

### mixture_alpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Inputs:** `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds each component's energy weighted by its mole fraction, plus the ideal mixing term.

### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component.

**Result:** A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds, for each pair, the two mole fractions times the factor times the pair's terms, written from recall and not checked against the paper.

### mixture_alpha_departure

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Works out `mixture_alpha`, then adds the departure energy to the residual part.

### sinh_cosh_terms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

## Properties at known conditions

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

**Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### state_derived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

**Method:** Calls `state`, then calculates the six response properties from its values.

### State::to_array

**In plain words:** Puts a set of state properties into a fixed list. Use it to pass results to code that reads values in order.

**Inputs:** `self`: any stored `State`; no value checks.

**Result:** Thirteen values in `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` order; units are those of `state`.

**It fails when:** Never; values are copied without checks.

**Method:** Copies the fields in the stated order.

### StateDerived::to_array

**In plain words:** Puts the six response properties into a fixed list. Use it when your output code needs a fixed field order.

**Inputs:** `self`: any stored `StateDerived`; no value checks.

**Result:** Six values in `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic` order; units are those of `state_derived`.

**It fails when:** Never; values are copied without checks.

**Method:** Copies the fields in the stated order.

### density_pt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

**Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### spinodal_densities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

**Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### flash_pt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

**Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

## Boiling and phase balance

### critical_point

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### saturation_t_from_ancillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Evaluates both density fits, then runs `saturation_t`.

### saturation_t_from_spinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### saturation_t

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### saturation_p

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### saturation_slopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### flash_ph

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_ps

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### flash_tq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### flash_pq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### flash_trho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

## Fitted boiling and surface properties

### ancillary_pressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical pressure.

### ancillary_liquid_density

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales one plus a power sum by critical density.

### ancillary_vapor_density

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical density.

### ancillary_pressure_dt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### ancillary_liquid_density_dt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### ancillary_vapor_density_dt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### surface_tension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Adds powers of the reduced distance below the critical temperature in list order.

### ancillary_liquid_density_batch

**In plain words:** Finds the liquid density for many temperatures in one call. Use it when you have a list of temperatures for one fitted set.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m^3; `t`: a slice of temperatures in K; `out`: a slice of results with the same length as `t`.

**Result:** Each element of `out` is the value or the error of `ancillary_liquid_density` for that temperature, with the same bits. The batch functions are in the Rust library only.

**It fails when:** The length of `out` differs from the length of `t` (`BatchError`). Then nothing is written. Each bad temperature gives its own error in its own element.

**Method:** Calls the scalar function for each element in chunks of at most 64 elements. The kernel is scalar.

### surface_tension_batch

**In plain words:** Finds the surface tension for many temperatures in one call. Use it when you have a list of temperatures for one fitted set.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `t`: a slice of temperatures in K; `out`: a slice of results with the same length as `t`.

**Result:** Each element of `out` is the value or the error of `surface_tension` for that temperature, with the same bits. The batch functions are in the Rust library only.

**It fails when:** The length of `out` differs from the length of `t` (`BatchError`). Then nothing is written. Each bad temperature gives its own error in its own element.

**Method:** Calls the scalar function for each element in chunks of at most 64 elements. The kernel is scalar.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use. Use it to log the kernel in a benchmark.

**Inputs:** none.

**Result:** The text `scalar`. The batch functions are in the Rust library only.

**It fails when:** It does not fail.

**Method:** Returns a fixed name.

### surface_tension_dt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the power sum with respect to temperature.

### ancillary_temperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

**Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### saturation_p_from_ancillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

**Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

## Gas behavior at low density

### virial_b

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### virial_c

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### virial_b_dt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### joule_thomson_zero_density

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### boyle_temperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### joule_thomson_inversion_zero_density

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

## Number operations

These methods support the generic Rust calculations.
They accept any stored floating-point values unless a domain is stated below.
They return numbers directly, rather than a `Result`.
Use compatible units for arithmetic; the methods do not track units.

### Float::from_f64

**In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to share constants between 32-bit and 64-bit code.

**Inputs:** `v`: any `f64` value, with any unit.

**Result:** The nearest value in the chosen type, with the same unit; very large values can become infinite.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Keeps `f64` unchanged or rounds to `f32` with ties to even.

### Float::to_f64

**In plain words:** Converts a number to 64-bit form. Use it when an output routine needs a 64-bit number.

**Inputs:** `self`: any `f32` or `f64` value, with any unit.

**Result:** The same value in `f64`, with the same unit and no new precision for a former `f32`.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Widens `f32` exactly or keeps `f64` unchanged.

### Float::from_u32

**In plain words:** Converts a non-negative whole number to the type used by your calculation. Use it for counts or integer exponents.

**Inputs:** `k`: an integer from 0 to 4294967295, without units.

**Result:** A floating-point number without units; exact for all `k < 2^24` in both supported types.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Converts through `f64`, then uses the chosen type conversion.

### Float::abs

**In plain words:** Finds the size of a number without its sign. Use it to compare an error with an allowed size.

**Inputs:** `self`: any stored number, with any unit.

**Result:** The non-negative magnitude, with the same unit; NaN stays NaN.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Clears the sign bit.

### Float::sqrt

**In plain words:** Finds a number whose square is the input. Use it when a calculation needs a square root.

**Inputs:** `self`: a non-negative value for a real result; the method accepts any stored number.

**Result:** Square root; the result unit is the square root of the input unit.

**It fails when:** It returns no error; negative inputs give NaN.

**Method:** Calls the matching `libm` square-root function.

### Float::exp

**In plain words:** Raises the constant e to the power you give. Use it to convert a natural logarithm back to a value.

**Inputs:** `self`: any stored number, without units.

**Result:** The exponential, without units; a large input can overflow.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` exponential function.

### Float::exp_m1

**In plain words:** Finds how far an exponential is above one. Use it for small inputs where direct subtraction loses useful digits.

**Inputs:** `self`: any stored number, without units.

**Result:** The exponential minus one, without units.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` exponential-minus-one function.

### Float::ln

**In plain words:** Finds a natural logarithm. Use it when your model expresses ratios on a logarithmic scale.

**Inputs:** `self`: a positive number without units for a finite real result; accepts any stored number.

**Result:** Natural logarithm, without units.

**It fails when:** It returns no error; zero gives negative infinity and negative values give NaN.

**Method:** Calls the matching `libm` natural-logarithm function.

### Float::ln_1p

**In plain words:** Finds the natural logarithm of one plus a number. Use it for small changes from one to preserve useful digits.

**Inputs:** `self`: a number > -1 without units for a finite real result; accepts any stored number.

**Result:** Natural logarithm of one plus the input, without units.

**It fails when:** It returns no error; -1 gives negative infinity and values below -1 give NaN.

**Method:** Calls the matching `libm` logarithm-of-one-plus function.

### Float::powf

**In plain words:** Raises a number to a real power. Use it for a model term with a non-integer exponent.

**Inputs:** `self`: base, without units for general real powers; `y`: real exponent without units; any stored values are accepted. Negative bases need a suitable integer exponent for a real result.

**Result:** The base raised to `y`, without units; zero to power zero is one.

**It fails when:** It returns no error; undefined real powers give NaN and large results can overflow.

**Method:** Calls the matching `libm` real-power function.

### Float::powi

**In plain words:** Raises a number to a non-negative whole-number power. Use it for integer powers in model terms.

**Inputs:** `self`: any stored base; `k`: exponent from 0 to 4294967295, without units.

**Result:** The integer power; input units are raised to `k`; exponent zero gives one even for zero base.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules. Work grows with `k`.

**Method:** Starts at one and multiplies by the base `k` times in order.

### Float::mul_add

**In plain words:** Multiplies two numbers and adds a third with one rounding step. Use it when this rounding rule is required by your calculation.

**Inputs:** `self`, `a`: any stored factors; `b`: any stored addend, with units compatible with their product.

**Result:** Product plus `b`, in the unit of `b`.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` fused multiply-add function.

### Float::is_finite

**In plain words:** Checks whether a number is finite. Use it to detect overflow or an invalid numeric result.

**Inputs:** `self`: any stored number, with any unit.

**Result:** `true` for a finite value; `false` for infinity or NaN.

**It fails when:** Never; it returns a Boolean without an error.

**Method:** Uses the type's finite-value check.

## Ordinary-water transport (Rust)

These functions use mass SI units, unlike the molar EOS functions above. Attribution:
International Association for the Properties of Water and Steam, R12-08 (2008), R15-11 (2011).

| Function | Inputs | Result |
|---|---|---|
| `water_viscosity(t, rho)` | Temperature K, mass density kg/m³ | Viscosity Pa s, without enhancement |
| `water_conductivity(t, rho)` | Temperature K, mass density kg/m³ | Conductivity W/(m K), without enhancement |
| `water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref)` | Above, plus (∂rho/∂p)T in kg/(m³ Pa) at the state and at 970.644 K at the same density | Viscosity Pa s with enhancement |
| `water_conductivity_enhanced(t, rho, &critical)` | Above, plus `WaterConductivityCritical`: cp, cv in J/(kg K), enhanced viscosity in Pa s, both density-pressure derivatives | Conductivity W/(m K) with enhancement |

```rust
let mu = ricemath_helmholtz::water_viscosity(298.15_f64, 998.0)?;
let lambda = ricemath_helmholtz::water_conductivity(298.15_f64, 998.0)?;
# Ok::<(), ricemath_helmholtz::Error>(())
```

All inputs must be finite, t > 0, rho >= 0, derivatives >= 0, cp >= cv > 0 and viscosity > 0.
Invalid inputs return `InvalidInput`; nonpositive or nonfinite results return `NoValue`.
The pressure-dependent physical ranges are in the module docs (release section 2.4).
The caller supplies stable water EOS properties and checks pressure and phase validity.

### water_viscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R12-08 base correlation.

### water_conductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R15-11 base correlation.

### water_viscosity_enhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R12-08 scientific critical enhancement.

### water_conductivity_enhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R15-11 scientific critical enhancement.

## Ice melting and sublimation (Rust)

### melting_pressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Languages:** Rust.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Method:** IAPWS R14-08(2011) melting-pressure equations.

### melting_range

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Languages:** Rust.

**Inputs:** ice, one of Ih, III, V, VI, VII.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

**Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### sublimation_pressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Languages:** Rust.

**Inputs:** t in K, finite, from 50 K to 273.16 K.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Method:** IAPWS R14-08(2011) Eq. 6.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
