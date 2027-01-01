# ricemath-helmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

## In plain words

This library works out how one liquid or gas behaves.
You give it a <abbr title="Model: numbers and rules that describe a substance.">model</abbr> of the substance, and it gives back numbers such as <abbr title="Pressure: force per unit of area, measured in pascals (Pa).">pressure</abbr> and boiling conditions; the library includes no data for real substances.

**What you can do with it:**

- Find the <abbr title="Pressure: force per unit of area, measured in pascals (Pa).">pressure</abbr> of gas in a closed tank from its <abbr title="Temperature: how hot a substance is, measured in kelvin (K).">temperature</abbr> and <abbr title="Density: amount of substance per unit of space, measured in mol/m³ here.">density</abbr> with [`state`](#state).
- Find the density at a known pressure and temperature with [`density_pt`](#density_pt).
- Find the boiling pressure at a given temperature with [`saturation_t`](#saturation_t).
- Use the ordinary-water functions [`water_viscosity`](#water_viscosity), [`water_viscosity_enhanced`](#water_viscosity_enhanced), [`water_conductivity`](#water_conductivity), [`water_conductivity_enhanced`](#water_conductivity_enhanced), [`melting_pressure`](#melting_pressure), `melting_range` and [`sublimation_pressure`](#sublimation_pressure) from JavaScript and TypeScript too (names in camelCase, for example `waterViscosity`; see the JavaScript page for units and examples). Use the six ordinary-water functions `water_viscosity`, `water_viscosity_enhanced`, `water_conductivity`, `water_conductivity_enhanced`, `melting_pressure` and `sublimation_pressure` from Go too (names in Pascal case, for example `WaterViscosity`, `WaterViscosityU` and `WaterViscosityPropagate`; see the Go page). JavaScript and R take a measured `t` for these six functions except `melting_range`. The Excel add-in has the same seven as `HELMHOLTZ.WATER_VISCOSITY`, `HELMHOLTZ.WATER_VISCOSITY_ENHANCED`, `HELMHOLTZ.WATER_CONDUCTIVITY`, `HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED`, `HELMHOLTZ.MELTING_PRESSURE`, `HELMHOLTZ.MELTING_RANGE` and `HELMHOLTZ.SUBLIMATION_PRESSURE` (units and one example with output on the Excel page; the ice form is a number 0 to 4).
- Find the boiling temperature at a given pressure with [`saturation_p`](#saturation_p).
- Find the liquid and vapor amounts after a heater adds <abbr title="Energy: the capacity to transfer heat or do work.">energy</abbr> with [`flash_ph`](#flash_ph).
- Estimate the <abbr title="Surface tension: force per length along a liquid surface.">surface tension</abbr> of a liquid with [`surface_tension`](#surface_tension).
- Check the inputs of a model before you use it with [`Fluid::check`](#fluidcheck).

**Who uses it:**

- Process engineers size heaters and coolers, so they need energy and <abbr title="Phase: a form of matter, such as liquid or vapor.">phase</abbr> results.
- Refrigeration designers pick working fluids, so they need boiling pressures at set temperatures.
- <abbr title="Thermodynamics: the study of heat, work and the properties of matter.">Thermodynamics</abbr> students test a model against a textbook, so they need <abbr title="Derivative: the rate at which a value changes as an input changes.">derivatives</abbr> and clear error kinds.
- Software developers embed these calculations in tools, so they need one small library with dependencies on `libm` and the shared number crate.

**Main topics:**

- [Equation of state](https://en.wikipedia.org/wiki/Equation_of_state): a rule that links temperature, pressure and density.
- [Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy): one energy function from which the other properties follow by slopes.
- [Phase transition](https://en.wikipedia.org/wiki/Phase_transition): the change between liquid and vapor, which the boiling functions find.
- [Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)): the end of the boiling line, found by `critical_point`.
- [Virial expansion](https://en.wikipedia.org/wiki/Virial_expansion): the first corrections to <abbr title="Ideal gas: a model gas with no interactions between molecules.">ideal-gas</abbr> behavior, used by the low-density functions.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): the solver step that most root searches use.
- [Surface tension](https://en.wikipedia.org/wiki/Surface_tension): the force per length at a liquid surface, found from fitted terms.

**Worked example:**
Take a model with no <abbr title="Residual term: an energy contribution from interactions between molecules.">residual terms</abbr>, so it acts as an <abbr title="Ideal gas: a model gas with no interactions between molecules.">ideal gas</abbr>, and set `r` to 8.314462618 J/(mol K).
Call `state` with `t` = 300 K and `rho` = 1000 mol/m³.
The pressure `p` is `rho * r * t`, which is 2 494 338.7854 Pa, or about 2.494 MPa, and `z` is 1.
A test in `tests/docs_overview.rs` runs this call and checks both values.

For an `f64` function `name`, the plain form takes `f64`; `name_f32` takes `f32` and rounds its result once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. Functions generic over `Float` accept `f32` directly through `name`. A ratio result is exact only when its formula is marked `exact` in `docs/number-forms.tsv`; otherwise each ratio is rounded once to `f64` before the plain calculation. A 64-bit integer that `f64` cannot hold exactly is an error. For example, `ancillary_liquid_density(&terms, 250.0, 800.0, 125.0)` gives `1200.0`, passing `125.0_f32` through the same generic function returns `1200.0_f32`; its `_u` form with an exact measurement returns value `1200.0` and standard deviation `0.0`, and its `_ratio` form with `250`, `800`, and `125` returns `1200.0`.

Use a model whose range covers your conditions.
Words such as <abbr title="Density: the amount of substance per unit of space, in mol/m³ here.">density</abbr>, <abbr title="Pressure: force per unit of area, in pascals (Pa) here.">pressure</abbr> and <abbr title="Flash: a calculation that finds the state and, where supported, the liquid and vapor amounts.">flash</abbr> are explained in the next section.

![Pressure against density at fixed temperature: a wave below the critical temperature, a flat point at it. Illustration, not to scale.](../images/pressure-density.svg)

*Pressure against density: illustration, not to scale.*

## Words to know

Reading links open Wikipedia articles for background; they are not sources for the implemented formulas.
The [Words to know](#words-to-know) list defines the page vocabulary.

- **[Fluid](https://en.wikipedia.org/wiki/Fluid):** a liquid or a gas made of one substance here.
- **[Model](https://en.wikipedia.org/wiki/Mathematical_model):** numbers and rules that describe a substance.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** a number that sets part of a model.
- **[Term](https://en.wikipedia.org/wiki/Summation):** one contribution to a sum in a model.
- **[Thermodynamics](https://en.wikipedia.org/wiki/Thermodynamics):** the study of heat, work and the properties of matter.
- **[Equation of state](https://en.wikipedia.org/wiki/Equation_of_state):** a model that links temperature, pressure and density.
- **[Mole (mol)](https://en.wikipedia.org/wiki/Mole_(unit)):** a unit that counts a fixed large number of molecules.
- **[Molar](https://en.wikipedia.org/wiki/Amount_of_substance):** measured in relation to moles rather than kilograms; energies are per mole, while molar density is moles per volume.
- **[Density](https://en.wikipedia.org/wiki/Density):** the amount of substance per unit of space, in mol/m³ here.
- **[Temperature](https://en.wikipedia.org/wiki/Temperature):** how hot a substance is, in kelvin (K) here.
- **[Pressure](https://en.wikipedia.org/wiki/Pressure):** force per unit of area, in pascals (Pa) here.
- **[Energy](https://en.wikipedia.org/wiki/Energy):** the capacity to transfer heat or do work, in joules (J).
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** stored energy plus the energy associated with pressure and volume, in J/mol here.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how energy is spread, in J/(mol K) here.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity):** heat needed for a unit rise in temperature, in J/(mol K) here; `cv` holds volume fixed and `cp` holds pressure fixed.
- **[Helmholtz energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy):** energy available to do work at fixed temperature and volume.
- **[Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy):** energy available to do work at fixed temperature and pressure.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a model gas with no interactions between molecules.
- **[Residual](https://en.wikipedia.org/wiki/Helmholtz_free_energy):** the part of a model that adds the effects of molecular interactions.
- **[Reduced](https://en.wikipedia.org/wiki/Reduced_properties):** scaled with a reference value so that the result has no unit; density is divided by reference density, while reduced inverse temperature is reference temperature divided by temperature.
- **[Derivative or slope](https://en.wikipedia.org/wiki/Derivative):** the rate at which one value changes as an input changes.
- **[Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative):** a derivative with other inputs held fixed.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(matter)):** a form of matter, such as liquid or vapor.
- **[Saturation or coexistence](https://en.wikipedia.org/wiki/Phase_equilibrium):** conditions where liquid and vapor can remain together in balance.
- **[Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)):** the temperature and pressure where the liquid and vapor become indistinguishable.
- **[Supercritical](https://en.wikipedia.org/wiki/Supercritical_fluid):** above both the model's critical temperature and pressure in the phase labels here.
- **[Stable](https://en.wikipedia.org/wiki/Thermodynamic_equilibrium):** the available state with the lowest Gibbs energy; mechanical stability alone means pressure rises with density.
- **[Flash](https://en.wikipedia.org/wiki/Flash_evaporation):** a calculation that finds the state and, where supported, the liquid and vapor amounts.
- **[Quality](https://en.wikipedia.org/wiki/Vapor_quality):** the fraction of moles in the vapor phase, from zero for liquid to one for vapor.
- **[Ancillary fit](https://en.wikipedia.org/wiki/Curve_fitting):** a short model fitted to data, often used to start a more detailed calculation.
- **[Virial coefficient](https://en.wikipedia.org/wiki/Virial_expansion):** a correction to ideal-gas behavior at low density.
- **[Boyle temperature](https://en.wikipedia.org/wiki/Boyle_temperature):** a temperature where the first low-density correction is zero.
- **[Joule-Thomson coefficient](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect):** the temperature response to a pressure change at fixed enthalpy.
- **[Compressibility](https://en.wikipedia.org/wiki/Compressibility):** how much density changes with pressure.
- **[Thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion):** how much volume changes with temperature.
- **[Fugacity coefficient](https://en.wikipedia.org/wiki/Fugacity):** a measure of departure from ideal-gas behavior used in phase balance.
- **[Surface tension](https://en.wikipedia.org/wiki/Surface_tension):** force per length at a liquid surface, in newtons per metre (N/m).
- **[Spinodal](https://en.wikipedia.org/wiki/Spinodal):** a density where a uniform state's pressure slope reaches zero.
- **[Gaussian](https://en.wikipedia.org/wiki/Gaussian_function):** a bell-shaped contribution to a model.
- **[Non-analytic](https://en.wikipedia.org/wiki/Analytic_function):** a contribution designed for the sharp behavior near a critical point.
- **[Planck-Einstein term](https://en.wikipedia.org/wiki/Einstein_solid):** a model contribution that describes molecular energy modes.
- **[Hyperbolic sine and cosine](https://en.wikipedia.org/wiki/Hyperbolic_functions):** two mathematical functions used in some ideal-gas models.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm):** the inverse of raising a fixed base to a power; natural logarithms use the base e.
- **[Exponential](https://en.wikipedia.org/wiki/Exponential_function):** the function that raises e to a power.
- **[Finite](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** neither infinite nor NaN, which means “not a number.”
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number stored with limited precision; Rust uses `f32` for 32 bits and `f64` for 64 bits.
- **[Root](https://en.wikipedia.org/wiki/Zero_of_a_function):** an input value that makes an equation's error zero.
- **[Branch](https://en.wikipedia.org/wiki/Inverse_function):** one family of solutions, such as the liquid-density or vapor-density choices here.
- **[Iteration](https://en.wikipedia.org/wiki/Iterative_method):** one repeated step that updates an estimate of a solution.
- **[Bracket](https://en.wikipedia.org/wiki/Root-finding_algorithms):** two limits that contain a solution with opposite signs of the error at the limits, or a solution at a limit.
- **[Converge](https://en.wikipedia.org/wiki/Rate_of_convergence):** approach a solution closely enough to meet the solver's stop rule.
- **[Newton method](https://en.wikipedia.org/wiki/Newton%27s_method):** improve an estimate with the local slope of the error.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** repeatedly halve a bracket to locate a solution.

- **[GERG-2008](https://en.wikipedia.org/wiki/Equation_of_state):** the name of a mixture equation-of-state model; the reducing and pair-term functions here implement recalled forms, not a verified copy of its paper.
- **[Lemmon-Jacobsen](https://en.wikipedia.org/wiki/Equation_of_state):** a different mixture model for combining component scales, abbreviated LJ here.
- **[Accuracy and precision](https://en.wikipedia.org/wiki/Accuracy_and_precision):** accuracy is closeness to the intended value; numerical precision is the number of useful stored digits.
- **[Data validation](https://en.wikipedia.org/wiki/Data_validation):** checks that inputs meet stated rules before calculation.
- **[Array](https://en.wikipedia.org/wiki/Array_(data_structure)):** a fixed ordered list whose positions identify its values.
- **[Additive identity](https://en.wikipedia.org/wiki/Additive_identity):** zero, which leaves a value unchanged when added.
- **[Mole fraction](https://en.wikipedia.org/wiki/Mole_fraction):** a component's share of all moles in a mixture; also called its composition here.
- **[Mixing rule](https://en.wikipedia.org/wiki/Combining_rules):** a rule for combining pure-component values and pair corrections into mixture values.
- **[Weighted sum](https://en.wikipedia.org/wiki/Weighted_sum):** a sum in which each contribution is multiplied by its assigned share or factor.
- **[Departure term](https://en.wikipedia.org/wiki/Excess_property):** the extra mixture-energy contribution from interactions between component pairs in these models.
- **[Product rule](https://en.wikipedia.org/wiki/Product_rule):** the rule for finding a derivative of multiplied factors.
- **[Chain rule](https://en.wikipedia.org/wiki/Chain_rule):** the rule for finding a derivative when one function's result is another function's input.
- **[Finite difference](https://en.wikipedia.org/wiki/Finite_difference):** a slope estimate from values at nearby input points.
- **[Cramer's rule](https://en.wikipedia.org/wiki/Cramer%27s_rule):** a way to solve a small set of linear equations using ratios of determinants, signed scale factors computed from the equations' coefficients.
- **[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon):** the gap from one to the next larger stored floating-point number, used here as the precision scale.
- **[Rounding](https://en.wikipedia.org/wiki/Rounding):** replacing a number by a nearby value that the chosen number type can store.
- **[Cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation):** loss of useful relative precision when nearby approximate values are subtracted.
- **[Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow):** a result too large in magnitude for the number type's finite range.
- **[Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow):** a result so small that the stored value loses relative precision or becomes zero.
- **[Reciprocal](https://en.wikipedia.org/wiki/Multiplicative_inverse):** one divided by a value; the reciprocal of density is molar volume here.
- **[Damping](https://en.wikipedia.org/wiki/Exponential_decay):** a factor that makes a contribution fade as an input moves away from its main region.
- **[Envelope](https://en.wikipedia.org/wiki/Gaussian_function):** a factor that controls the outer shape and size of a model contribution.
- **[Exponentiation](https://en.wikipedia.org/wiki/Exponentiation):** raising a base to a power; the exponent specifies that power.
- **[Fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation):** a multiplication and addition performed with one final rounding step.
- **[Compressibility factor](https://en.wikipedia.org/wiki/Compressibility_factor):** pressure divided by ideal-gas pressure at the same temperature and molar density; stored as `z`.
- **[Internal energy](https://en.wikipedia.org/wiki/Internal_energy):** energy stored within a substance; stored per mole as `u` here.
- **[Speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound):** the speed of a small pressure disturbance; stored as `w` here.
- **[Isothermal](https://en.wikipedia.org/wiki/Isothermal_process):** at fixed temperature.
- **[Isentropic](https://en.wikipedia.org/wiki/Isentropic_process):** at fixed entropy.
- **[Isobaric](https://en.wikipedia.org/wiki/Isobaric_process):** at fixed pressure.
- **[Isochoric](https://en.wikipedia.org/wiki/Isochoric_process):** at fixed volume or, for a fixed amount, fixed density.
- **[Lever rule](https://en.wikipedia.org/wiki/Lever_rule):** the rule that recovers a phase fraction or a bulk property by weighting the two phase endpoints.
- **[Clausius-Clapeyron relation](https://en.wikipedia.org/wiki/Clausius%E2%80%93Clapeyron_relation):** in its general form, the boiling-pressure slope equals the molar enthalpy change divided by temperature times the molar-volume change.
- **[Molar volume](https://en.wikipedia.org/wiki/Molar_volume):** volume per mole, the reciprocal of molar density.
- **[Correlation](https://en.wikipedia.org/wiki/Curve_fitting):** an empirical formula fitted to data, as in the water transport formulas here.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** resistance to flow, measured in pascal seconds (Pa s).
- **[Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity):** heat flow per area for a unit temperature gradient, measured in W/(m K).
- **[Correlation length](https://en.wikipedia.org/wiki/Correlation_length):** the distance over which local density fluctuations, small departures from the average density, remain related.
- **[Critical enhancement](https://en.wikipedia.org/wiki/Critical_phenomena):** the extra transport contribution from fluctuations near the critical point.
- **[Melting](https://en.wikipedia.org/wiki/Melting):** a change from solid to liquid.
- **[Sublimation](https://en.wikipedia.org/wiki/Sublimation_(phase_transition)):** a direct change from solid to vapor.
- **[Ice form](https://en.wikipedia.org/wiki/Ice):** a crystal structure of solid water; Ih, III, V, VI and VII label different structures.
- **[Interval](https://en.wikipedia.org/wiki/Interval_(mathematics)):** the values between two endpoints, including the endpoints when stated.
- **[Scalar](https://en.wikipedia.org/wiki/Scalar_processor):** evaluating one number at a time in the batch implementation.
- **[Kernel](https://en.wikipedia.org/wiki/Compute_kernel):** the calculation routine selected to process a batch.
- **[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data):** processing several numbers with one processor instruction; AVX2 and NEON name supported instruction sets.
- **[Benchmark](https://en.wikipedia.org/wiki/Benchmark_(computing)):** a repeatable measurement of a program's performance.
- **[Boolean](https://en.wikipedia.org/wiki/Boolean_data_type):** a result with the two possible values `true` and `false`.
- **[SI units](https://en.wikipedia.org/wiki/International_System_of_Units):** the shared measurement system used here; K is kelvin, Pa is pascal, J is joule, W is watt, N is newton, m is metre, kg is kilogram and s is second.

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

## Numbers with an uncertainty

In release 0.2.0, Rust uses the measured types shared by the ricemath libraries
through `ricemath-core` (dependency alias `num_core`). The existing
`uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` paths
re-export those types; `Fraction` is available at the crate root and in `uncertain`.
A shared `Measured` goes directly into any `_u` function.
`Measured::from_fraction` rounds a fraction once and sets `std_dev` to zero;
zero means no measurement uncertainty, not exact floating-point representation.

Rust API change for 0.2.0: `Measured::new` returns
`num_core::measured::UncertainError`. The `_u` and `_propagate` signatures keep
Helmholtz's `uncertain::UncertainError`; `?` converts the shared error with the
same input name, reason and text. `Propagated` and `Budget` remain library types.

The functions that have a `_u` form take measured numbers (a value and a standard deviation) and give the result with its standard deviation. Each `_u` section below names the warning `near_limit`, the corners and the jumps of its function. The [guide](../guide/numbers-with-an-uncertainty.md) explains them with an example. The functions that take a fluid record or arrays of terms take plain numbers only.

## Fluid data and derivative sets

### Ideal::check

**In plain words:** Checks whether your ideal-gas model has valid numbers. Use this before you use a new set of coefficients.

**More detail:** The result says whether the ideal-gas coefficients can be evaluated under the stated rules. This is [data validation](https://en.wikipedia.org/wiki/Data_validation): it checks each number and each required positive scale. Passing the check does not establish a physical range or guarantee finite results at every temperature.

**How it fits:** Use this for an isolated ideal part before [`alpha0`](#alpha0), or use [`Fluid::check`](#fluidcheck) to check the complete model.

**Inputs:** `self`: ideal coefficients without units, with the shared ideal input rules.

**Result:** `Ok(())` if every field passes.

**It fails when:** A field breaks the ideal rules; returns `InvalidInput` with its name.

**Method:** Checks constants, then power terms, then Planck-Einstein terms in list order.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#idealcheck); complete (definition).

### Residual::check

**In plain words:** Checks whether your model for molecular interactions has valid numbers. Use this to catch bad coefficients before a calculation.

**More detail:** The result says whether all three stored residual term lists satisfy their mathematical rules. The [data validation](https://en.wikipedia.org/wiki/Data_validation) visits power, Gaussian and non-analytic terms in that order. Accepted coefficients can still have undefined derivatives at a later evaluation point.

**How it fits:** Use this before [`alphar`](#alphar) when working with residual terms alone; [`Fluid::check`](#fluidcheck) also checks the ideal part and physical constants.

**Inputs:** `self`: residual coefficients without units, with the shared residual input rules.

**Result:** `Ok(())` if every field passes.

**It fails when:** A field breaks the residual rules; returns `InvalidInput` with its name.

**Method:** Checks power, Gaussian and non-analytic terms in that order.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#residualcheck); complete (definition).

### Fluid::check

**In plain words:** Checks all of the data that you supply for a substance. Use this when you load a new model.

**More detail:** The result confirms that the constants and both energy parts satisfy the input rules. This [data validation](https://en.wikipedia.org/wiki/Data_validation) stops at the first bad field, so its name tells you what to correct. It does not compare the model with measurements or establish its physical accuracy.

**How it fits:** Call this when loading caller data, then use [`state`](#state) or a solver such as [`density_pt`](#density_pt). The separate [`Ideal::check`](#idealcheck) and [`Residual::check`](#residualcheck) methods check smaller pieces.

**Inputs:** `self`: the fluid constants and coefficients under the shared input rules.

**Result:** `Ok(())` if the model passes the mathematical checks.

**It fails when:** A constant is not finite and positive, `rho_max <= rho_crit`, or a coefficient fails its check; returns `InvalidInput`.

**Method:** Checks the eight constants, the density limit, the ideal part and the residual part in that order.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#fluidcheck); complete (definition).

### Derivs::zero

**In plain words:** Makes an empty set of energy contributions. Use it as a starting point when you add model terms.

**More detail:** The result is a neutral starting value for an energy sum. Zero is the [additive identity](https://en.wikipedia.org/wiki/Additive_identity), so adding this set changes none of the six fields. It represents no contribution, rather than a complete fluid state.

**How it fits:** Start a sum here and add contributions with [`Derivs::plus`](#derivsplus), then use [`Derivs::to_array`](#derivsto_array) if an ordered output is needed.

**Inputs:** None; choose `f32` or `f64` as the number type.

**Result:** A `Derivs` with six zeros, without units.

**It fails when:** Never; this method does not return an error.

**Method:** Sets each field to zero.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#derivs-accessors); complete (definition).

### Derivs::plus

**In plain words:** Combines two contributions to energy and its rates of change. Use it when both contributions describe the same conditions.

**More detail:** The result combines matching energy values and matching derivatives. It uses ordinary [addition](https://en.wikipedia.org/wiki/Addition) on each field without rescaling or changing the variables. Both sets must therefore describe the same reduced conditions, and an overflowing sum is not caught here.

**How it fits:** Combine [`alpha0`](#alpha0) and [`alphar`](#alphar), or add [`sinh_cosh_terms`](#sinh_cosh_terms) to an ideal part, with this method.

**Inputs:** `self`, `other`: derivative sets without units; any stored values are accepted.

**Result:** A `Derivs` with corresponding fields added.

**It fails when:** It returns no error; NaN and overflow pass into the result.

**Method:** Adds each pair of corresponding fields.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#derivs-accessors); complete (definition).

### Derivs::to_array

**In plain words:** Puts the six energy values into a fixed list. Use it to pass them to code that reads values in order.

**More detail:** The result exposes the stored energy and slopes in a fixed order. This [array](https://en.wikipedia.org/wiki/Array_(data_structure)) conversion copies values without evaluating the model or changing precision. Field positions carry meaning, so keep the documented order when passing results to other code.

**How it fits:** Use this after [`alpha0`](#alpha0), [`alphar`](#alphar) or [`Derivs::plus`](#derivsplus) when an output routine expects an ordered list.

**Inputs:** `self`: a derivative set without units; any stored values are accepted.

**Result:** Six numbers in `a, a_d, a_t, a_dd, a_dt, a_tt` order, without units.

**It fails when:** Never; values are copied without checks.

**Method:** Copies fields in the stated order.

**Sources:** method in [docs/methods/fluid.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/fluid.md#derivs-accessors); complete (definition).

## Energy models

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**More detail:** The result separates the ideal energy value from its density and temperature slopes. The method adds logarithms, powers and molecular energy contributions called [Planck-Einstein terms](https://en.wikipedia.org/wiki/Einstein_solid). It uses decaying exponentials and small-difference functions to avoid losing digits. Density must be positive because its logarithm appears in the ideal energy.

**How it fits:** Add [`alphar`](#alphar) for molecular interactions, or call [`state`](#state) to obtain physical properties directly. Add [`sinh_cosh_terms`](#sinh_cosh_terms) separately if your ideal model includes them.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

**Sources:** method in [docs/methods/ideal.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ideal.md#alpha0); gap: no source that was read supports it yet; Span (2000): not read; the locator is missing.

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**More detail:** The result contains the interaction energy and the slopes needed for pressure and other properties. The method uses [addition](https://en.wikipedia.org/wiki/Addition) in a fixed order: power plus Gaussian, then non-analytic. Expanded derivatives allow zero density without dividing by it. A non-analytic term can still be undefined at its critical factor's zero.

**How it fits:** Pair this with [`alpha0`](#alpha0) to form the full energy. [`state`](#state) uses both parts, while [`virial_b`](#virial_b) uses the residual slope at zero density.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

**Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

**Sources:** method in [docs/methods/residual.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/residual.md#alphar); complete (definition).

### power_terms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**More detail:** The result isolates contributions built from powers of density and inverse temperature. The method uses the [product rule](https://en.wikipedia.org/wiki/Product_rule) to differentiate each power and any density damping factor. Expanded expressions preserve the zero-density limits without division by density. Terms are added in the caller's list order.

**How it fits:** Use [`alphar`](#alphar) to include the other stored residual kinds, or combine this result with [`gauss_terms`](#gauss_terms) yourself.

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

**Sources:** method in [docs/methods/residual.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/residual.md#power_terms); gap: no source that was read supports it yet; Span et al. (2003): not read; the locator is missing.

### gauss_terms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**More detail:** The result isolates contributions concentrated near chosen density and temperature centers. Each [Gaussian function](https://en.wikipedia.org/wiki/Gaussian_function) multiplies a power by a bell-shaped exponential, and expanded derivatives give its slopes. Zero density is accepted, but very small bell tails can underflow in the chosen number type.

**How it fits:** Use [`alphar`](#alphar) for the complete stored residual model, or compare with [`gerg_terms`](#gerg_terms) when selecting the bell shape required by caller data.

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

**Sources:** method in [docs/methods/residual.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/residual.md#gauss_terms); gap: no source that was read supports it yet; Span et al. (2003): not read; the locator is missing.

### nonanalytic_terms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**More detail:** The result isolates contributions designed to describe sharp changes near a critical point. The method applies the [chain rule](https://en.wikipedia.org/wiki/Chain_rule) to a critical factor and its decaying envelope. The derivatives remain usable at zero density, but a zero critical factor gives `NoValue`. Very small tails can underflow, especially in `f32`.

**How it fits:** Use [`alphar`](#alphar) to include these alongside [`power_terms`](#power_terms) and [`gauss_terms`](#gauss_terms).

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

**Sources:** method in [docs/methods/residual.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/residual.md#nonanalytic_terms); gap: no source that was read supports it yet; Wagner et al. (2002): not read; the locator is missing; Span et al. (2003): not read; the locator is missing.

### double_exp_terms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**More detail:** The result isolates terms damped as either density or inverse temperature grows. The [product rule](https://en.wikipedia.org/wiki/Product_rule) combines independently evaluated density and temperature factors into each derivative. Expanded density factors support zero density; a non-finite final field gives `NoValue`.

**How it fits:** Use [`power_terms`](#power_terms) when damping depends only on density. Add this contribution with [`Derivs::plus`](#derivsplus) when a caller model needs terms beyond those stored by [`alphar`](#alphar).

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

**Sources:** method in [docs/methods/residual.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/residual.md#double_exp_terms); complete (derived).

### gerg_terms

**In plain words:** Finds the contribution of one special kind of bell-shaped term to energy and its rates of change. Use it when your model has terms of this kind.

**More detail:** The result isolates the exponential-Gaussian contribution used by this mixture model. The method applies the [product rule](https://en.wikipedia.org/wiki/Product_rule) to powers and a density envelope containing both square and linear offsets. It expands density derivatives so that zero density is allowed. Finite input coefficients do not guarantee finite output at every reduced condition.

**How it fits:** [`departure`](#departure) uses this term kind for pair interactions. Use [`gauss_terms`](#gauss_terms) for the different bell form in the ordinary residual model.

**Inputs:** `terms`: a list with no units; finite `n, t, epsilon, gamma`, integer `d` from 1 to 64, and finite `eta, beta` >= 0; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each GERG-2008 exponential-Gaussian term and its derivatives, then adds them in list order.

### reducing_gerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**More detail:** The result sets the scales used to turn a mixture's temperature and density into numbers without units. This [mixing rule](https://en.wikipedia.org/wiki/Combining_rules) adds pure-component contributions and pair contributions, using reciprocal density as the volume scale. It also differentiates those sums with respect to composition. The implementation was written from recall, so these rules do not establish agreement with the unread paper.

**How it fits:** Pass the scales to [`mixture_alpha`](#mixture_alpha) or [`mixture_alpha_departure`](#mixture_alpha_departure). [`reducing_lj`](#reducing_lj) is an alternative that requires its own pair parameters.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds the pure-component parts and the GERG-2008 pair parts, written from recall and not checked against the paper.

### reducing_lj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**More detail:** The result gives mixture scales and their composition slopes. This [mixing rule](https://en.wikipedia.org/wiki/Combining_rules) starts with mole-fraction averages of temperature and reciprocal density, then adds a product correction for each pair. Pair corrections can have either sign, but the resulting scales must be positive and finite. The implementation was written from recall and was not checked against the papers.

**How it fits:** Pass the result to [`mixture_alpha`](#mixture_alpha). Choose [`reducing_gerg`](#reducing_gerg) only when your model supplies that method's different pair parameters.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds mole-fraction averages and a product term for each pair, written from recall and not checked against the papers.

### mixture_alpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**More detail:** The result keeps ideal and residual mixture energy separate, with slopes in reduced variables and composition. The method forms a [weighted sum](https://en.wikipedia.org/wiki/Weighted_sum) of component energies. Each mole fraction also multiplies its own logarithm to account for ideal mixing. A component with zero mole fraction contributes no energy, but its ideal composition slope is negative infinity. Composition slopes here hold the supplied reducing values fixed.

**How it fits:** Get scales from [`reducing_gerg`](#reducing_gerg) or [`reducing_lj`](#reducing_lj) first. Use [`mixture_alpha_departure`](#mixture_alpha_departure) when pair departure terms are also required.

**Inputs:** `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds each component's energy weighted by its mole fraction, plus the ideal mixing term.

### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**More detail:** The result is the extra mixture energy beyond the component contributions, together with its slopes. The method forms a [weighted sum](https://en.wikipedia.org/wiki/Weighted_sum) of pair energies, weighting each by both mole fractions and the pair factor. It also writes composition slopes into the caller's output list. This implementation was written from recall and was not checked against the paper.

**How it fits:** Use [`mixture_alpha`](#mixture_alpha) for the component contributions, or [`mixture_alpha_departure`](#mixture_alpha_departure) to combine both stages.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component.

**Result:** A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds, for each pair, the two mole fractions times the factor times the pair's terms, written from recall and not checked against the paper.

### mixture_alpha_departure

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**More detail:** The result contains mixture energy with pair interactions included in its residual part. The method uses [addition](https://en.wikipedia.org/wiki/Addition) to combine the component model and the departure model, including their composition slopes. It inherits both stages' input rules and does not supply mixture coefficients.

**How it fits:** This joins [`mixture_alpha`](#mixture_alpha) and [`departure`](#departure) in one call. Supply scales from [`reducing_gerg`](#reducing_gerg) or [`reducing_lj`](#reducing_lj) first.

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Works out `mixture_alpha`, then adds the departure energy to the residual part.

### sinh_cosh_terms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**More detail:** The result adds temperature-dependent ideal energy without adding density derivatives. The method rewrites [hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions) using decaying exponentials, so it need not form a large positive exponential. Small-difference forms preserve digits near zero. A non-finite value or derivative still gives `NoValue`.

**How it fits:** Add this to [`alpha0`](#alpha0) with [`Derivs::plus`](#derivsplus) when the caller's ideal model specifies these extra terms.

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

**Sources:** method in [docs/methods/ideal.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ideal.md#sinh_cosh_terms); complete (derived).

## Properties at known conditions

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**More detail:** The result gives properties of one uniform state at the supplied temperature and density. The method uses [thermodynamic relations](https://en.wikipedia.org/wiki/Thermodynamic_potential) to turn ideal and residual energy slopes into pressure, energies and response values. A small-change logarithm preserves digits in the fugacity calculation near ideal-gas behavior. This call rejects mechanical instability but does not compare alternative phase states or enforce `rho_max`.

**How it fits:** Use [`density_pt`](#density_pt) first when density is unknown, or [`flash_pt`](#flash_pt) for a stable state with a phase label. Use [`state_derived`](#state_derived) for additional response properties.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

**Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

**Sources:** method in [docs/methods/state.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/state.md#state); gap: no source that was read supports it yet; Span (2000): not read; the locator is missing.

### state_derived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**More detail:** The result measures how the state responds to compression, heating and a pressure drop. The method applies [thermodynamic relations](https://en.wikipedia.org/wiki/Thermodynamic_potential) to a checked state, combining its pressure slopes, heat capacities and sound speed. Dividing by a small response denominator can amplify numerical error. A non-finite response gives `NoValue`.

**How it fits:** This calls [`state`](#state) first. Use [`StateDerived::to_array`](#statederivedto_array) to export the response values in a fixed order.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

**Method:** Calls `state`, then calculates the six response properties from its values.

**Sources:** method in [docs/methods/state.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/state.md#state_derived); complete (derived).

### State::to_array

**In plain words:** Puts a set of state properties into a fixed list. Use it to pass results to code that reads values in order.

**More detail:** The result is an ordered copy of all stored state fields. The [array](https://en.wikipedia.org/wiki/Array_(data_structure)) conversion preserves each value and its unit without recalculating properties. It also copies invalid values if the stored state was constructed directly.

**How it fits:** Use this after [`state`](#state) or [`flash_pt`](#flash_pt) when output code expects positional fields; [`StateDerived::to_array`](#statederivedto_array) exports the separate response set.

**Inputs:** `self`: any stored `State`; no value checks.

**Result:** Thirteen values in `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` order; units are those of `state`.

**It fails when:** Never; values are copied without checks.

**Method:** Copies the fields in the stated order.

**Sources:** method in [docs/methods/state.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/state.md#state-accessors); complete (definition).

### StateDerived::to_array

**In plain words:** Puts the six response properties into a fixed list. Use it when your output code needs a fixed field order.

**More detail:** The result is an ordered copy of the six stored response properties. This [array](https://en.wikipedia.org/wiki/Array_(data_structure)) conversion preserves the documented field order and performs no arithmetic. It does not recheck whether stored values are finite.

**How it fits:** Obtain the response set from [`state_derived`](#state_derived). Use [`State::to_array`](#stateto_array) for the basic state properties instead.

**Inputs:** `self`: any stored `StateDerived`; no value checks.

**Result:** Six values in `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic` order; units are those of `state_derived`.

**It fails when:** Never; values are copied without checks.

**Method:** Copies the fields in the stated order.

**Sources:** method in [docs/methods/state.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/state.md#statederived-accessors); complete (definition).

### density_pt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**More detail:** The result is a density whose model pressure matches the requested pressure. [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) uses pressure error divided by its density slope to improve each branch estimate. The search stays within the density limit and accepts only mechanically stable roots. For the stable choice, it compares Gibbs energy between the available roots and favors vapor on a tie.

**How it fits:** Pass the density to [`state`](#state) for properties, or call [`flash_pt`](#flash_pt) to perform both steps. Use [`saturation_t`](#saturation_t) to obtain both coexisting densities rather than select one branch.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

**Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

**Sources:** method in [docs/methods/density.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/density.md#density_pt); gap: no source that was read supports it yet.

### spinodal_densities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**More detail:** The result marks where the pressure stops rising with density on a uniform-state curve. The method scans for sign changes of the pressure slope and uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) to refine them. It returns the least and greatest roots found in its finite scan range. The scan cannot promise to detect every possible root of an arbitrary caller model.

**How it fits:** [`saturation_t_from_spinodal`](#saturation_t_from_spinodal) uses these limits to start a coexistence search. [`critical_point`](#critical_point) finds where the two usual limits meet.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

**Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

**Sources:** method in [docs/methods/density.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/density.md#spinodal_densities); gap: no source that was read supports it yet.

### flash_pt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**More detail:** The result combines a stable density, its properties and a phase label. The [Gibbs-energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) comparison is performed by the density solver before state properties are evaluated. The phase label uses the supplied critical constants. A state on the saturation line selects vapor rather than assigning a liquid-vapor fraction.

**How it fits:** This joins [`density_pt`](#density_pt) and [`state`](#state). Use [`flash_ph`](#flash_ph), [`flash_ps`](#flash_ps) or a quality flash when two-phase amounts are required.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

**Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_pt); complete (definition).

## Boiling and phase balance

### critical_point

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**More detail:** The result locates a nearby state where the first two density slopes of pressure vanish. [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) adjusts density and inverse temperature, using differences between nearby evaluations for the needed higher slopes. These finite differences limit relative accuracy to about machine epsilon raised to 0.8, with `f32` about 1e-3 or better. A start near the intended solution matters, and non-analytic terms can make the solve fail.

**How it fits:** Compare this with the model's supplied critical constants before using [`saturation_t`](#saturation_t). [`spinodal_densities`](#spinodal_densities) follows the stability limits below the critical point.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### saturation_t_from_ancillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**More detail:** The result is a phase-balance solution, even though fitted curves provide its starting values. The method evaluates liquid and vapor density fits before applying [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) to coexistence. The fits need to provide useful starts; their own accuracy is not the final solver's accuracy. Close to the critical point, a small density separation makes solving more sensitive to rounding.

**How it fits:** This connects [`ancillary_liquid_density`](#ancillary_liquid_density) and [`ancillary_vapor_density`](#ancillary_vapor_density) to [`saturation_t`](#saturation_t). Use [`saturation_t_from_spinodal`](#saturation_t_from_spinodal) when no fits are available.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Evaluates both density fits, then runs `saturation_t`.

### saturation_t_from_spinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**More detail:** The result finds coexisting phases without caller density estimates. The method uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) in pressure between stability limits to match the phases' Gibbs energies, then refines the densities. It needs a usable pressure interval and distinct liquid and vapor branches. A failed scan or branch solve can prevent a result.

**How it fits:** This starts with [`spinodal_densities`](#spinodal_densities) and finishes with [`saturation_t`](#saturation_t). Use [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) when suitable fitted starts are already available.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### saturation_t

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**More detail:** The result gives two densities at the same temperature, pressure and Gibbs energy. [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method), in the implemented Akasaka form, changes both densities together to remove the two mismatches. The solver rejects a collapse to one density rather than reporting it as coexistence. Near the critical point the starts must be close, and rounding has a larger effect on the density gap.

**How it fits:** Get starts from [`ancillary_liquid_density`](#ancillary_liquid_density) and [`ancillary_vapor_density`](#ancillary_vapor_density), or use [`saturation_t_from_spinodal`](#saturation_t_from_spinodal). Follow with [`vaporization`](#vaporization) when heat and pressure-slope results are needed.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

**Sources:** method in [docs/methods/saturation.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation.md#saturation_t); gap: no source that was read supports it yet; Akasaka (2008): not read; the locator is missing.

### saturation_p

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**More detail:** The result gives the temperature and two densities that coexist at the chosen pressure. [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) removes pressure and Gibbs-energy mismatches by changing all three unknowns. The method solves the small linear step equations with Cramer's rule, then halves steps that leave valid conditions. The phases must remain distinct, and close starts matter near the critical point.

**How it fits:** Use [`saturation_p_from_ancillary`](#saturation_p_from_ancillary) to obtain fitted starts automatically. Use [`saturation_t`](#saturation_t) instead when temperature is the known input.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

**Sources:** method in [docs/methods/saturation_p.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation_p.md#saturation_p); gap: no source that was read supports it yet.

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**More detail:** The result gives the energy and entropy changes between saturated liquid and vapor. The method subtracts endpoint properties and uses the [Clausius-Clapeyron relation](https://en.wikipedia.org/wiki/Clausius%E2%80%93Clapeyron_relation) in its general form. Dividing the enthalpy change by temperature times the molar-volume change gives the pressure slope. Small endpoint differences near the critical point make the result sensitive to rounding. A failed endpoint state prevents the complete result.

**How it fits:** This combines [`saturation_t`](#saturation_t) with [`state`](#state) at each endpoint. Use [`saturation_slopes`](#saturation_slopes) to follow further properties along the boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

**Sources:** method in [docs/methods/saturation.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation.md#vaporization); complete (derived).

### saturation_slopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**More detail:** The result follows each phase as boiling temperature changes, rather than holding its density fixed. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) combines the saturation pressure slope with pressure and energy derivatives to obtain density and enthalpy slopes. Small pressure-density slopes near the critical point can magnify numerical error. A non-finite slope gives `NoValue`.

**How it fits:** This builds on [`vaporization`](#vaporization) and endpoint [`state`](#state) values. Use [`state_derived`](#state_derived) for responses of a single uniform state instead.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

**Sources:** method in [docs/methods/saturation.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation.md#saturation_slopes); complete (derived).

### flash_ph

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**More detail:** The result finds conditions that match the specified pressure and enthalpy. Inside the coexistence interval, the [lever rule](https://en.wikipedia.org/wiki/Lever_rule) sets the vapor mole fraction from the endpoint enthalpies. Outside that interval, bisection changes temperature until a stable single-phase state matches the target. The temperature bracket must contain an acceptable solution.

**How it fits:** Use [`flash_pt`](#flash_pt) when temperature is known, or [`flash_ps`](#flash_ps) when entropy is known instead of enthalpy. [`flash_pq`](#flash_pq) accepts the vapor fraction directly.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_ph); gap: no source that was read supports it yet.

### flash_ps

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**More detail:** The result finds conditions that match the specified pressure and entropy. Inside the coexistence interval, the [lever rule](https://en.wikipedia.org/wiki/Lever_rule) sets the vapor mole fraction from endpoint entropies. Outside that interval, bisection changes temperature until a stable single-phase state matches the target. A target outside the supplied temperature bracket has no acceptable result.

**How it fits:** Use [`flash_ph`](#flash_ph) for an enthalpy target, or [`flash_pq`](#flash_pq) when the vapor fraction is already known.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_ps); gap: no source that was read supports it yet.

### flash_tq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**More detail:** The result describes coexisting phases with the requested vapor mole fraction. The [lever rule](https://en.wikipedia.org/wiki/Lever_rule) combines endpoint energies and molar volumes with that fraction. Bulk density is the reciprocal of the combined molar volume, rather than an arithmetic average of densities. Fractions at either endpoint select the corresponding saturated phase.

**How it fits:** This uses [`saturation_t`](#saturation_t) and endpoint [`state`](#state) values. Use [`flash_pq`](#flash_pq) when pressure is known instead of temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_tq); complete (derived).

### flash_pq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**More detail:** The result describes coexisting phases at the requested pressure and vapor mole fraction. The [lever rule](https://en.wikipedia.org/wiki/Lever_rule) combines endpoint energies and molar volumes after finding the boiling temperature. Bulk density comes from the combined volume, so directly averaging the two densities would give a different answer. The supplied starts must permit the underlying saturation solve to converge.

**How it fits:** This builds on [`saturation_p`](#saturation_p). Use [`flash_tq`](#flash_tq) when temperature is the known input, or [`flash_ph`](#flash_ph) to infer the vapor fraction from enthalpy.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_pq); complete (derived).

### flash_trho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**More detail:** The result distinguishes a uniform state from a liquid-vapor split at the supplied bulk density. Below the critical temperature, density between the saturated endpoints indicates a split. The [lever rule](https://en.wikipedia.org/wiki/Lever_rule) finds its vapor fraction from bulk and endpoint molar volumes. Outside that interval, or at higher temperature, the method evaluates a uniform state. A coexistence calculation can fail before a split is decided.

**How it fits:** This uses [`saturation_t`](#saturation_t) to find the endpoints and [`state`](#state) for uniform properties. [`flash_tq`](#flash_tq) accepts the phase amount directly instead of inferring it from volume.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

**Sources:** method in [docs/methods/flash.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/flash.md#flash_trho); complete (derived).

## Fitted boiling and surface properties

### ancillary_pressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**More detail:** The result is a fitted boiling pressure, with accuracy set by the caller's coefficients. The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) turns a scaled sum of powers of the distance below the critical temperature into a pressure ratio. Multiplying by critical pressure restores physical units. The mathematical domain alone does not establish a fit's physical range.

**How it fits:** Use this for an estimate, or combine it with density fits through [`saturation_p_from_ancillary`](#saturation_p_from_ancillary). [`ancillary_pressure_dt`](#ancillary_pressure_dt) gives the fit's temperature slope.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical pressure.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_pressure); complete (definition).

### ancillary_liquid_density

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**More detail:** The result is a fitted saturated-liquid density. The method uses [addition](https://en.wikipedia.org/wiki/Addition) to form one plus a sum of powers of the distance below the critical temperature, then scales by critical density. Fit accuracy depends on the supplied coefficients. The result is not checked by matching liquid and vapor Gibbs energies.

**How it fits:** Use it with [`ancillary_vapor_density`](#ancillary_vapor_density) to start [`saturation_t_from_ancillary`](#saturation_t_from_ancillary). [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) gives the fitted slope.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales one plus a power sum by critical density.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_liquid_density); complete (definition).

### ancillary_vapor_density

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**More detail:** The result is a fitted saturated-vapor density. The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) converts a scaled power sum into a density ratio, which is multiplied by critical density. This can describe a large density change with a short coefficient list. Accuracy and physical range depend on that list, rather than a phase-balance calculation.

**How it fits:** Pair this with [`ancillary_liquid_density`](#ancillary_liquid_density) for starting densities. [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) refines them into a coexistence solution.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical density.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_vapor_density); complete (definition).

### ancillary_pressure_dt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**More detail:** The result is the temperature slope of the fitted pressure, rather than the pressure itself. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) differentiates the power sum, temperature scale and outer exponential. At the critical endpoint, a power below one can make the slope non-finite even when the fitted value is finite.

**How it fits:** Use [`ancillary_pressure`](#ancillary_pressure) for the fitted value. Use [`vaporization`](#vaporization) for a pressure slope derived from phase balance instead of a fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_pressure_dt); complete (derived).

### ancillary_liquid_density_dt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**More detail:** The result is the temperature slope of the liquid-density fit. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) differentiates each power and changes from reduced temperature distance to physical temperature. A power below one can make the slope non-finite at the critical temperature. The slope describes the caller's fit, including its physical limitations.

**How it fits:** Use [`ancillary_liquid_density`](#ancillary_liquid_density) for the value. Use [`saturation_slopes`](#saturation_slopes) for the slope of a solved coexistence curve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_liquid_density_dt); complete (derived).

### ancillary_vapor_density_dt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**More detail:** The result is the temperature slope of the vapor-density fit. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) carries the derivative through the power sum and exponential. A power below one can make the critical-endpoint slope non-finite. A finite fitted density therefore does not guarantee a finite slope.

**How it fits:** Use [`ancillary_vapor_density`](#ancillary_vapor_density) for the value, or [`saturation_slopes`](#saturation_slopes) for a slope obtained from phase balance.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#ancillary_vapor_density_dt); complete (derived).

### surface_tension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**More detail:** The result estimates the force per length along a liquid surface. The method uses [addition](https://en.wikipedia.org/wiki/Addition) to sum powers of the distance below the critical temperature. Each supplied coefficient contributes in list order, and all powers vanish at the critical endpoint. Fit accuracy depends on caller data.

**How it fits:** Use [`surface_tension_dt`](#surface_tension_dt) for its temperature slope, or [`surface_tension_batch`](#surface_tension_batch) for many temperatures.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Adds powers of the reduced distance below the critical temperature in list order.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#surface_tension); complete (definition).

### ancillary_liquid_density_batch

**In plain words:** Finds the liquid density for many temperatures in one call. Use it when you have a list of temperatures for one fitted set.

**More detail:** The result list holds the same density or error as separate calls at each temperature. This [scalar](https://en.wikipedia.org/wiki/Scalar_processor) evaluation is the default; a bad temperature affects its own output entry. A length mismatch is checked before any output is written. The optional `simd` feature can select a processor-specific kernel while preserving scalar results.

**How it fits:** Use [`ancillary_liquid_density`](#ancillary_liquid_density) for one temperature. [`batch_kernel`](#batch_kernel) identifies the selected implementation for a performance measurement.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m^3; `t`: a slice of temperatures in K; `out`: a slice of results with the same length as `t`.

**Result:** Each element of `out` is the value or the error of `ancillary_liquid_density` for that temperature, with the same bits. The batch functions are in the Rust library only.

**It fails when:** The length of `out` differs from the length of `t` (`BatchError`). Then nothing is written. Each bad temperature gives its own error in its own element.

**Method:** Calls the scalar function for each element in chunks of at most 64 elements. The kernel is scalar.

### surface_tension_batch

**In plain words:** Finds the surface tension for many temperatures in one call. Use it when you have a list of temperatures for one fitted set.

**More detail:** The result list holds the same surface tension or error as separate calls at each temperature. The default [scalar](https://en.wikipedia.org/wiki/Scalar_processor) method evaluates entries in bounded chunks. A length mismatch leaves the entire output unchanged, while individual input errors remain local to their entries. The optional `simd` feature can select a processor-specific kernel while preserving scalar results.

**How it fits:** Use [`surface_tension`](#surface_tension) for one temperature and [`batch_kernel`](#batch_kernel) to identify the selected implementation.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `t`: a slice of temperatures in K; `out`: a slice of results with the same length as `t`.

**Result:** Each element of `out` is the value or the error of `surface_tension` for that temperature, with the same bits. The batch functions are in the Rust library only.

**It fails when:** The length of `out` differs from the length of `t` (`BatchError`). Then nothing is written. Each bad temperature gives its own error in its own element.

**Method:** Calls the scalar function for each element in chunks of at most 64 elements. The kernel is scalar.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use. Use it to log the kernel in a benchmark.

**More detail:** The result names the implementation selected for batch work. The default is scalar evaluation, while the optional [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) feature can select `avx2` on supported x86_64 hardware or `neon` on ARM64. Selection also depends on the build features, so the name describes this build and processor. The call does not run a timing measurement.

**How it fits:** Record this with measurements of [`ancillary_liquid_density_batch`](#ancillary_liquid_density_batch) or [`surface_tension_batch`](#surface_tension_batch).

**Inputs:** none.

**Result:** The text `scalar`. The batch functions are in the Rust library only.

**It fails when:** It does not fail.

**Method:** Returns a fixed name.

### surface_tension_dt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**More detail:** The result is the slope of the surface-tension fit as temperature changes. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) differentiates each power of reduced temperature distance and applies its temperature scale. Powers below one can give a non-finite slope at the critical endpoint even though surface tension itself is zero there.

**How it fits:** Use [`surface_tension`](#surface_tension) for the fitted force per length. [`ancillary_pressure_dt`](#ancillary_pressure_dt) applies similar differentiation to a different fitted property.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the power sum with respect to temperature.

**Sources:** method in [docs/methods/ancillary.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/ancillary.md#surface_tension_dt); complete (derived).

### density_pt_u

**In plain words:** Finds `density_pt` with its standard deviation in mol/m³ from independent measured inputs.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): each slope times the standard deviation of its input, combined as a root of summed squares.

**How it fits:** [`density_pt`](#density_pt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** Shared number-core `num_core::measured::Measured<f64>` values in the plain function's SI units. Fluid or fit coefficients and solver settings are fixed. `density_pt_u` measures pressure and temperature; the virial forms measure temperature; `ancillary_temperature_u` measures critical temperature, critical pressure and pressure, with an exact lower search bound.

**Result:** `num_core::measured::Uncertain<f64>` with the plain result's exact bits, its standard deviation, and an optional `near_limit` warning if an input at two standard deviations leaves the domain.

**It fails when:** The plain call fails, or a finite slope cannot be resolved at a corner, jump or infinite derivative (`Unavailable`). Call the plain function for its detailed domain error.

**Method:** Independent first-order propagation. Central differences check both sides and two step widths, with one-sided estimates at domain edges. Precision: f64; derivative estimates are numerical and do not represent a covariance matrix for fitted coefficients.

**Sources:** same method as [`density_pt`](#density_pt).

### virial_b_u

**In plain words:** Finds `virial_b` with its standard deviation in m³/mol from independent measured inputs.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): each slope times the standard deviation of its input, combined as a root of summed squares.

**How it fits:** [`virial_b`](#virial_b) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** Shared number-core `num_core::measured::Measured<f64>` values in the plain function's SI units. Fluid or fit coefficients and solver settings are fixed. `density_pt_u` measures pressure and temperature; the virial forms measure temperature; `ancillary_temperature_u` measures critical temperature, critical pressure and pressure, with an exact lower search bound.

**Result:** `num_core::measured::Uncertain<f64>` with the plain result's exact bits, its standard deviation, and an optional `near_limit` warning if an input at two standard deviations leaves the domain.

**It fails when:** The plain call fails, or a finite slope cannot be resolved at a corner, jump or infinite derivative (`Unavailable`). Call the plain function for its detailed domain error.

**Method:** Independent first-order propagation using the analytic temperature derivative `virial_b_dt`. Precision: f64; derivative estimates are numerical and do not represent a covariance matrix for fitted coefficients.

**Sources:** same method as [`virial_b`](#virial_b).

### virial_c_u

**In plain words:** Finds `virial_c` with its standard deviation in m⁶/mol² from independent measured inputs.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): each slope times the standard deviation of its input, combined as a root of summed squares.

**How it fits:** [`virial_c`](#virial_c) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** Shared number-core `num_core::measured::Measured<f64>` values in the plain function's SI units. Fluid or fit coefficients and solver settings are fixed. `density_pt_u` measures pressure and temperature; the virial forms measure temperature; `ancillary_temperature_u` measures critical temperature, critical pressure and pressure, with an exact lower search bound.

**Result:** `num_core::measured::Uncertain<f64>` with the plain result's exact bits, its standard deviation, and an optional `near_limit` warning if an input at two standard deviations leaves the domain.

**It fails when:** The plain call fails, or a finite slope cannot be resolved at a corner, jump or infinite derivative (`Unavailable`). Call the plain function for its detailed domain error.

**Method:** Independent first-order propagation. Central differences check both sides and two step widths, with one-sided estimates at domain edges. Precision: f64; derivative estimates are numerical and do not represent a covariance matrix for fitted coefficients.

**Sources:** same method as [`virial_c`](#virial_c).

### joule_thomson_zero_density_u

**In plain words:** Finds `joule_thomson_zero_density` with its standard deviation in K/Pa from independent measured inputs.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): each slope times the standard deviation of its input, combined as a root of summed squares.

**How it fits:** [`joule_thomson_zero_density`](#joule_thomson_zero_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** Shared number-core `num_core::measured::Measured<f64>` values in the plain function's SI units. Fluid or fit coefficients and solver settings are fixed. `density_pt_u` measures pressure and temperature; the virial forms measure temperature; `ancillary_temperature_u` measures critical temperature, critical pressure and pressure, with an exact lower search bound.

**Result:** `num_core::measured::Uncertain<f64>` with the plain result's exact bits, its standard deviation, and an optional `near_limit` warning if an input at two standard deviations leaves the domain.

**It fails when:** The plain call fails, or a finite slope cannot be resolved at a corner, jump or infinite derivative (`Unavailable`). Call the plain function for its detailed domain error.

**Method:** Independent first-order propagation. Central differences check both sides and two step widths, with one-sided estimates at domain edges. Precision: f64; derivative estimates are numerical and do not represent a covariance matrix for fitted coefficients.

**Sources:** same method as [`joule_thomson_zero_density`](#joule_thomson_zero_density).

### ancillary_temperature_u

**In plain words:** Finds `ancillary_temperature` with its standard deviation in K from independent measured inputs.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): each slope times the standard deviation of its input, combined as a root of summed squares.

**How it fits:** [`ancillary_temperature`](#ancillary_temperature) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** Shared number-core `num_core::measured::Measured<f64>` values in the plain function's SI units. Fluid or fit coefficients and solver settings are fixed. `density_pt_u` measures pressure and temperature; the virial forms measure temperature; `ancillary_temperature_u` measures critical temperature, critical pressure and pressure, with an exact lower search bound.

**Result:** `num_core::measured::Uncertain<f64>` with the plain result's exact bits, its standard deviation, and an optional `near_limit` warning if an input at two standard deviations leaves the domain.

**It fails when:** The plain call fails, or a finite slope cannot be resolved at a corner, jump or infinite derivative (`Unavailable`). Call the plain function for its detailed domain error.

**Method:** Independent first-order propagation. Central differences check both sides and two step widths, with one-sided estimates at domain edges. Precision: f64; derivative estimates are numerical and do not represent a covariance matrix for fitted coefficients.

**Sources:** same method as [`ancillary_temperature`](#ancillary_temperature).

### ancillary_pressure_u

**In plain words:** Finds the saturation pressure in Pa when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure`](#ancillary_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_pressure`](#ancillary_pressure).

**Result:** The value in Pa with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure`](#ancillary_pressure).

### ancillary_pressure_u_f32

**In plain words:** Finds the saturation pressure in Pa when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure`](#ancillary_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_pressure`](#ancillary_pressure).

**Result:** The value in Pa with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure`](#ancillary_pressure).

### ancillary_pressure_propagate

**In plain words:** Finds the saturation pressure in Pa and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure`](#ancillary_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_pressure`](#ancillary_pressure).

**Result:** The value in Pa with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure`](#ancillary_pressure).

### ancillary_pressure_dt_u

**In plain words:** Finds the slope of the saturation pressure in Pa/K when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure_dt`](#ancillary_pressure_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_pressure_dt`](#ancillary_pressure_dt).

**Result:** The value in Pa/K with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure_dt`](#ancillary_pressure_dt).

### ancillary_pressure_dt_u_f32

**In plain words:** Finds the slope of the saturation pressure in Pa/K when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure_dt`](#ancillary_pressure_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_pressure_dt`](#ancillary_pressure_dt).

**Result:** The value in Pa/K with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure_dt`](#ancillary_pressure_dt).

### ancillary_pressure_dt_propagate

**In plain words:** Finds the slope of the saturation pressure in Pa/K and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_pressure_dt`](#ancillary_pressure_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_pressure_dt`](#ancillary_pressure_dt).

**Result:** The value in Pa/K with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_pressure_dt`](#ancillary_pressure_dt).

### ancillary_liquid_density_u

**In plain words:** Finds the saturated liquid density in mol/m^3 when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density`](#ancillary_liquid_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_liquid_density`](#ancillary_liquid_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density`](#ancillary_liquid_density).

### ancillary_liquid_density_u_f32

**In plain words:** Finds the saturated liquid density in mol/m^3 when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density`](#ancillary_liquid_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_liquid_density`](#ancillary_liquid_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density`](#ancillary_liquid_density).

### ancillary_liquid_density_propagate

**In plain words:** Finds the saturated liquid density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density`](#ancillary_liquid_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_liquid_density`](#ancillary_liquid_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density`](#ancillary_liquid_density).

### ancillary_liquid_density_dt_u

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

### ancillary_liquid_density_dt_u_f32

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

### ancillary_liquid_density_dt_propagate

**In plain words:** Finds the slope of the liquid density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt).

### ancillary_vapor_density_u

**In plain words:** Finds the saturated vapor density in mol/m^3 when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density`](#ancillary_vapor_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_vapor_density`](#ancillary_vapor_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density`](#ancillary_vapor_density).

### ancillary_vapor_density_u_f32

**In plain words:** Finds the saturated vapor density in mol/m^3 when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density`](#ancillary_vapor_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_vapor_density`](#ancillary_vapor_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density`](#ancillary_vapor_density).

### ancillary_vapor_density_propagate

**In plain words:** Finds the saturated vapor density in mol/m^3 and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density`](#ancillary_vapor_density) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_vapor_density`](#ancillary_vapor_density).

**Result:** The value in mol/m^3 with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density`](#ancillary_vapor_density).

### ancillary_vapor_density_dt_u

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

### ancillary_vapor_density_dt_u_f32

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

### ancillary_vapor_density_dt_propagate

**In plain words:** Finds the slope of the vapor density in mol/(m^3 K) and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

**Result:** The value in mol/(m^3 K) with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt).

### surface_tension_u

**In plain words:** Finds the surface tension in N/m when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension`](#surface_tension) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`surface_tension`](#surface_tension).

**Result:** The value in N/m with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension`](#surface_tension).

### surface_tension_u_f32

**In plain words:** Finds the surface tension in N/m when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension`](#surface_tension) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`surface_tension`](#surface_tension).

**Result:** The value in N/m with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension`](#surface_tension).

### surface_tension_propagate

**In plain words:** Finds the surface tension in N/m and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension`](#surface_tension) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`surface_tension`](#surface_tension).

**Result:** The value in N/m with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension`](#surface_tension).

### surface_tension_dt_u

**In plain words:** Finds the slope of the surface tension in N/(m K) when the temperature is a measured number with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension_dt`](#surface_tension_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`surface_tension_dt`](#surface_tension_dt).

**Result:** The value in N/(m K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension_dt`](#surface_tension_dt).

### surface_tension_dt_u_f32

**In plain words:** Finds the slope of the surface tension in N/(m K) when the temperature is a measured number with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension_dt`](#surface_tension_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature (value and standard deviation in K); the terms and the critical constants are the plain arguments of [`surface_tension_dt`](#surface_tension_dt).

**Result:** The value in N/(m K) with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension_dt`](#surface_tension_dt).

### surface_tension_dt_propagate

**In plain words:** Finds the slope of the surface tension in N/(m K) and its full gradient from arrays of value and standard deviation of the temperature.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): it is the slope with respect to the temperature, from the exact derivative of the fit, times the standard deviation of the temperature. With the temperature plus or minus 2 standard deviations outside `0 < t <= t_crit` the result comes with the warning `near_limit` that names `t`. There is no corner and no jump inside the range. At `t = t_crit` the slope can be infinite (a term with a small exponent): an exact temperature gives standard deviation 0 in the `_u` form, and a temperature with a standard deviation gives an unavailable result with the reason.

**How it fits:** [`surface_tension_dt`](#surface_tension_dt) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: array of one temperature value in K; `std_dev`: array of one standard deviation in K; `corr`: none or a 1 by 1 table with 1 on the diagonal. The terms and the critical constants are the plain arguments of [`surface_tension_dt`](#surface_tension_dt).

**Result:** The value in N/(m K) with its standard deviation and an optional warning and the gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or the slope is infinite and cannot be used (`Unavailable`).

**Method:** Exact derivative of the power sums, then the propagation sum.

**Sources:** same method as [`surface_tension_dt`](#surface_tension_dt).

### ancillary_temperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**More detail:** The result inverts the caller's pressure fit within a temperature interval. [Bisection](https://en.wikipedia.org/wiki/Bisection_method) repeatedly halves the interval using the logarithm of fitted pressure divided by target pressure. Comparing logarithms avoids forming a raw pressure difference over a wide pressure range. The bracket and fit must support the target; a successful inversion does not establish phase balance.

**How it fits:** Use [`ancillary_pressure`](#ancillary_pressure) to evaluate the forward fit. [`saturation_p_from_ancillary`](#saturation_p_from_ancillary) uses this estimate to start a full solve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

**Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

**Also in Ada:** `Ancillary.Ancillary_Temperature (Terms, T_Crit, P_Crit, T_Min, P)` gives the temperature in K (`Res.Result`). `P` is in Pa. A bad `t_min` or `p` gives an invalid-input error with that name; a `P` below the fit at `T_Min` gives a no-value error. Example: with `Terms = [(-4.0, 1.0)]`, `T_Crit = 400.0` and `P_Crit = 1.0e6`, `P = 2.63597138115727E+05` (the fit at 300 K) and `T_Min = 200.0` give `3.00000000000000E+02`; `T_Min = 500.0` gives an invalid-input error named `t_min`.

**Sources:** method in [docs/methods/saturation_p.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation_p.md#ancillary_temperature); complete (definition).

### saturation_p_from_ancillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**More detail:** The result is a solved boiling state at the requested pressure. The method first uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) to invert the pressure fit, then evaluates both density fits at that estimate. Those three estimates start the full saturation solver. Poor starts or a target outside the fitted bracket can prevent convergence.

**How it fits:** This joins [`ancillary_temperature`](#ancillary_temperature), the density fits and [`saturation_p`](#saturation_p). Use [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) when temperature is known instead.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

**Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

**Also in Ada:** `Saturation_P_Auto.Saturation_P_From_Ancillary (Fluid, Pressure, Liquid, Vapor, T_Min, P)` in the generic child package `Ricemath_Helmholtz.Saturation_P_Auto`. It gives the `Saturation_P.Saturation` record (T in K, densities in mol/m^3, iterations), or the error of the first step that fails. The replay of `tests/data/saturation_auto.tsv` checks it.

**Sources:** method in [docs/methods/saturation_p.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/saturation_p.md#saturation_p_from_ancillary); complete (definition).

## Gas behavior at low density

### virial_b

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**More detail:** The result is the coefficient of the first density correction to ideal-gas pressure. The [virial expansion](https://en.wikipedia.org/wiki/Virial_expansion) obtains it from the first residual density derivative at zero density, divided by reference density. The method evaluates that limit directly rather than extrapolating from small positive densities. This coefficient alone does not describe a dense fluid.

**How it fits:** Use [`virial_c`](#virial_c) for the next correction, [`virial_b_dt`](#virial_b_dt) for temperature dependence, or [`state`](#state) for properties at a finite density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#virial_b); complete (derived).

### virial_c

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**More detail:** The result is the coefficient of the squared-density correction to ideal-gas pressure. The [virial expansion](https://en.wikipedia.org/wiki/Virial_expansion) obtains it from the second residual density derivative at zero density and the squared reference density. Zero-density evaluation avoids a numerical extrapolation. Keeping this extra coefficient still does not guarantee accuracy at high density.

**How it fits:** Combine it with [`virial_b`](#virial_b) for a longer low-density expansion. Use [`state`](#state) when the full model at a specified density is needed.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#virial_c); complete (derived).

### virial_b_dt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**More detail:** The result measures how the first gas-density correction changes with physical temperature. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) converts a mixed residual derivative in reduced inverse temperature into this temperature slope. Evaluating at zero density avoids subtracting nearby computed virial coefficients. The result remains a low-density property.

**How it fits:** This differentiates [`virial_b`](#virial_b) and supplies the temperature term used by [`joule_thomson_zero_density`](#joule_thomson_zero_density).

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#virial_b_dt); complete (derived).

### joule_thomson_zero_density

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**More detail:** The result gives the limiting temperature response to a pressure change at fixed enthalpy. The [Joule-Thomson relation](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect) combines temperature times the slope of the second virial coefficient minus that coefficient, divided by ideal-gas heat capacity. It describes the zero-density limit rather than a finite-density state. The ideal energy model supplies the heat capacity in the denominator.

**How it fits:** This uses [`virial_b`](#virial_b) and [`virial_b_dt`](#virial_b_dt). Use [`state_derived`](#state_derived) for the response at a specified finite density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#joule_thomson_zero_density); complete (derived).

### boyle_temperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**More detail:** The result locates one zero of the second virial coefficient in the supplied temperature interval. [Bisection](https://en.wikipedia.org/wiki/Bisection_method) keeps the half interval that brackets a zero, stopping at a zero or adjacent stored temperatures. The implementation returns the last midpoint after its step limit. Multiple roots can lie inside a bracket, and agreeing endpoint signs can hide them.

**How it fits:** Use [`virial_b`](#virial_b) to inspect the correction directly. [`joule_thomson_inversion_zero_density`](#joule_thomson_inversion_zero_density) finds a different zero related to cooling during a pressure drop.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#boyle_temperature); complete (definition).

### joule_thomson_inversion_zero_density

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**More detail:** The result locates a zero of temperature times the second virial coefficient's slope minus the coefficient. [Bisection](https://en.wikipedia.org/wiki/Bisection_method) refines a temperature bracket with opposite endpoint signs or accepts an endpoint zero. It stops at a zero or adjacent stored temperatures, with a fixed step limit. This inversion condition differs from setting the virial coefficient itself to zero.

**How it fits:** Use [`joule_thomson_zero_density`](#joule_thomson_zero_density) to evaluate the limiting response. Use [`boyle_temperature`](#boyle_temperature) to locate a zero of the second virial coefficient instead.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

**Sources:** method in [docs/methods/virial.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/methods/virial.md#joule_thomson_inversion_zero_density); complete (definition).

## Number operations

These methods support the generic Rust calculations.
They accept any stored floating-point values unless a domain is stated below.
They return numbers directly, rather than a `Result`.
Use compatible units for arithmetic; the methods do not track units.

### Float::from_f64

**In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to share constants between 32-bit and 64-bit code.

**More detail:** The result expresses a constant in the calculation's chosen precision. The [rounding](https://en.wikipedia.org/wiki/Rounding) step is needed only when converting to `f32`; ties go to the value with an even last stored bit. A value outside the smaller type's finite range can become infinite.

**How it fits:** Use [`Float::from_u32`](#floatfrom_u32) for counts and [`Float::to_f64`](#floatto_f64) to widen an output for reporting.

**Inputs:** `v`: any `f64` value, with any unit.

**Result:** The nearest value in the chosen type, with the same unit; very large values can become infinite.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Keeps `f64` unchanged or rounds to `f32` with ties to even.

### Float::to_f64

**In plain words:** Converts a number to 64-bit form. Use it when an output routine needs a 64-bit number.

**More detail:** The result places the stored number in the wider supported type. This [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) preserves every finite `f32` value exactly and leaves `f64` values unchanged. It cannot recover digits already lost in an earlier calculation.

**How it fits:** Use [`Float::from_f64`](#floatfrom_f64) to convert constants in the opposite direction. [`Float::is_finite`](#floatis_finite) can check a value before reporting it.

**Inputs:** `self`: any `f32` or `f64` value, with any unit.

**Result:** The same value in `f64`, with the same unit and no new precision for a former `f32`.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Widens `f32` exactly or keeps `f64` unchanged.

### Float::from_u32

**In plain words:** Converts a non-negative whole number to the type used by your calculation. Use it for counts or integer exponents.

**More detail:** The result converts a count or non-negative integer exponent into the chosen floating type. The method converts through `f64`, then applies [rounding](https://en.wikipedia.org/wiki/Rounding) if `f32` cannot represent the integer exactly. Large counts can lose integer precision in `f32` while remaining finite.

**How it fits:** Use [`Float::from_f64`](#floatfrom_f64) for non-integer constants. [`Float::powi`](#floatpowi) accepts the integer exponent directly without this conversion.

**Inputs:** `k`: an integer from 0 to 4294967295, without units.

**Result:** A floating-point number without units; exact for all `k < 2^24` in both supported types.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Converts through `f64`, then uses the chosen type conversion.

### Float::abs

**In plain words:** Finds the size of a number without its sign. Use it to compare an error with an allowed size.

**More detail:** The result keeps a number's magnitude and removes its sign. The [absolute-value](https://en.wikipedia.org/wiki/Absolute_value) operation clears the sign bit without changing finite precision. NaN remains NaN, so a magnitude test alone does not replace a finite-value check.

**How it fits:** Solvers use this to compare step sizes; use [`Float::is_finite`](#floatis_finite) to reject invalid numeric values first. [`Float::sqrt`](#floatsqrt) is another non-negative-result operation with a different domain.

**Inputs:** `self`: any stored number, with any unit.

**Result:** The non-negative magnitude, with the same unit; NaN stays NaN.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Clears the sign bit.

### Float::sqrt

**In plain words:** Finds a number whose square is the input. Use it when a calculation needs a square root.

**More detail:** The result is the non-negative real square root when the input has one. The method delegates [square-root](https://en.wikipedia.org/wiki/Square_root) evaluation to the matching `libm` routine. Negative inputs produce NaN rather than a typed library error.

**How it fits:** [`state`](#state) uses this to turn squared sound speed into speed. Use [`Float::is_finite`](#floatis_finite) when checking a directly computed result.

**Inputs:** `self`: a non-negative value for a real result; the method accepts any stored number.

**Result:** Square root; the result unit is the square root of the input unit.

**It fails when:** It returns no error; negative inputs give NaN.

**Method:** Calls the matching `libm` square-root function.

### Float::exp

**In plain words:** Raises the constant e to the power you give. Use it to convert a natural logarithm back to a value.

**More detail:** The result is the natural exponential of the input. The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) is evaluated by the matching `libm` routine. Large positive inputs can overflow and large negative inputs can underflow. For an exponential minus one near zero, a dedicated operation preserves more digits.

**How it fits:** Use [`Float::ln`](#floatln) for the inverse operation and [`Float::exp_m1`](#floatexp_m1) for a small difference from one. [`alpha0`](#alpha0) uses stable exponential forms internally.

**Inputs:** `self`: any stored number, without units.

**Result:** The exponential, without units; a large input can overflow.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` exponential function.

### Float::exp_m1

**In plain words:** Finds how far an exponential is above one. Use it for small inputs where direct subtraction loses useful digits.

**More detail:** The result is the exponential minus one without first rounding a value close to one. The `libm` method avoids [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation), the loss of useful digits when nearby values are subtracted. This helps for small inputs but does not remove overflow limits at large positive inputs.

**How it fits:** Use [`Float::exp`](#floatexp) when the full exponential is needed. [`alpha0`](#alpha0) and [`sinh_cosh_terms`](#sinh_cosh_terms) use this small-difference form.

**Inputs:** `self`: any stored number, without units.

**Result:** The exponential minus one, without units.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` exponential-minus-one function.

### Float::ln

**In plain words:** Finds a natural logarithm. Use it when your model expresses ratios on a logarithmic scale.

**More detail:** The result gives the power of e that would reproduce a positive input. The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) is evaluated by the matching `libm` routine. Zero gives negative infinity and a negative input gives NaN. Inputs close to one often need a small-change form to preserve digits already present in the change.

**How it fits:** Use [`Float::exp`](#floatexp) for the inverse operation. Use [`Float::ln_1p`](#floatln_1p) when your input is naturally expressed as one plus a small change.

**Inputs:** `self`: a positive number without units for a finite real result; accepts any stored number.

**Result:** Natural logarithm, without units.

**It fails when:** It returns no error; zero gives negative infinity and negative values give NaN.

**Method:** Calls the matching `libm` natural-logarithm function.

### Float::ln_1p

**In plain words:** Finds the natural logarithm of one plus a number. Use it for small changes from one to preserve useful digits.

**More detail:** The result evaluates the logarithm of one plus the input without rounding that sum first. This `libm` form reduces [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation) when the input is close to zero. Its finite real domain stops above minus one, where the logarithm's argument would reach zero.

**How it fits:** Use [`Float::ln`](#floatln) for a general positive value. [`state`](#state) uses this small-change form for the fugacity coefficient near ideal-gas behavior.

**Inputs:** `self`: a number > -1 without units for a finite real result; accepts any stored number.

**Result:** Natural logarithm of one plus the input, without units.

**It fails when:** It returns no error; -1 gives negative infinity and values below -1 give NaN.

**Method:** Calls the matching `libm` logarithm-of-one-plus function.

### Float::powf

**In plain words:** Raises a number to a real power. Use it for a model term with a non-integer exponent.

**More detail:** The result raises a base to a general real exponent. The method delegates [exponentiation](https://en.wikipedia.org/wiki/Exponentiation) to the matching `libm` routine. A negative base needs an appropriate integer exponent for a real result, and a mathematically large result can overflow.

**How it fits:** Use [`Float::powi`](#floatpowi) for a non-negative integer exponent. The residual evaluators such as [`power_terms`](#power_terms) use real powers for temperature dependence.

**Inputs:** `self`: base, without units for general real powers; `y`: real exponent without units; any stored values are accepted. Negative bases need a suitable integer exponent for a real result.

**Result:** The base raised to `y`, without units; zero to power zero is one.

**It fails when:** It returns no error; undefined real powers give NaN and large results can overflow.

**Method:** Calls the matching `libm` real-power function.

### Float::powi

**In plain words:** Raises a number to a non-negative whole-number power. Use it for integer powers in model terms.

**More detail:** The result raises the stored base to a non-negative integer power. This [exponentiation](https://en.wikipedia.org/wiki/Exponentiation) method starts with one and performs one multiplication per exponent count in a fixed order. Runtime therefore grows with the exponent, and a finite base can still overflow or underflow. The empty product for exponent zero is one.

**How it fits:** Use [`Float::powf`](#floatpowf) for a general real exponent. [`power_terms`](#power_terms) uses bounded integer density powers.

**Inputs:** `self`: any stored base; `k`: exponent from 0 to 4294967295, without units.

**Result:** The integer power; input units are raised to `k`; exponent zero gives one even for zero base.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules. Work grows with `k`.

**Method:** Starts at one and multiplies by the base `k` times in order.

### Float::mul_add

**In plain words:** Multiplies two numbers and adds a third with one rounding step. Use it when this rounding rule is required by your calculation.

**More detail:** The result is a product plus an addend with only one final rounding step. The [fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation) method can preserve a small remainder that separate multiplication and addition would round differently. It delegates to `libm` and still follows floating-point rules for invalid values and overflow.

**How it fits:** Use [`Float::is_finite`](#floatis_finite) to check the numeric result. [`Derivs::plus`](#derivsplus) uses ordinary field addition instead of this fused operation.

**Inputs:** `self`, `a`: any stored factors; `b`: any stored addend, with units compatible with their product.

**Result:** Product plus `b`, in the unit of `b`.

**It fails when:** It returns no error; NaN and infinite results follow the floating-point rules.

**Method:** Calls the matching `libm` fused multiply-add function.

### Float::is_finite

**In plain words:** Checks whether a number is finite. Use it to detect overflow or an invalid numeric result.

**More detail:** The result distinguishes usable finite stored values from infinities and NaN. This [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) classification tests the stored representation without changing its value. A finite value can still be physically invalid, such as a negative temperature.

**How it fits:** [`Fluid::check`](#fluidcheck) combines finite checks with physical-constant domain rules. Use [`Float::abs`](#floatabs) when a valid number's magnitude is needed.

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

**More detail:** The result measures resistance to flow using mass density rather than molar density. The IAPWS base method multiplies a dilute-gas factor by a density correction for [viscosity](https://en.wikipedia.org/wiki/Viscosity). It leaves out the extra near-critical contribution. Positive mathematical inputs alone do not establish the pressure-dependent physical validity range.

**How it fits:** Use [`water_viscosity_enhanced`](#water_viscosity_enhanced) when stable water-model derivatives are available. [`water_conductivity`](#water_conductivity) gives the separate heat-transport property.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R12-08 base correlation.

### water_conductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**More detail:** The result measures heat transport using mass density rather than molar density. The IAPWS base method multiplies a dilute-gas factor by a density correction for [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity). It leaves out the extra near-critical contribution. The caller must check the pressure-dependent physical range separately from the mathematical input checks.

**How it fits:** Use [`water_conductivity_enhanced`](#water_conductivity_enhanced) when the required water-model properties are available. [`water_viscosity`](#water_viscosity) gives resistance to flow instead.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R15-11 base correlation.

### water_viscosity_enhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**More detail:** The result includes the near-critical increase in resistance to flow. The IAPWS method uses density-pressure response relative to a reference state to estimate a [correlation length](https://en.wikipedia.org/wiki/Correlation_length), the distance over which density fluctuations are related. That length sets a multiplier on the base viscosity. Caller-supplied derivatives must come from a stable ordinary-water model and use the stated mass units.

**How it fits:** This extends [`water_viscosity`](#water_viscosity). Its enhanced viscosity can supply the viscosity input of [`water_conductivity_enhanced`](#water_conductivity_enhanced).

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R12-08 scientific critical enhancement.

### water_conductivity_enhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**More detail:** The result includes extra heat transport from density fluctuations near the critical point. The IAPWS method adds a [critical enhancement](https://en.wikipedia.org/wiki/Critical_phenomena) to the base conductivity, using the supplied heat capacities, viscosity and density response. The density response sets a correlation length that controls this contribution. The caller must supply stable water properties in mass units and check the physical range.

**How it fits:** This extends [`water_conductivity`](#water_conductivity). Obtain its viscosity input from [`water_viscosity_enhanced`](#water_viscosity_enhanced) when applying the full enhanced model.

**Languages:** Rust.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

**Method:** IAPWS R15-11 scientific critical enhancement.

## Ice melting and sublimation (Rust)

### melting_pressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**More detail:** The result gives the pressure on the melting curve of the selected ice form. The IAPWS [melting](https://en.wikipedia.org/wiki/Melting) method uses a separate scaled-temperature equation for each supported form. Its stated uncertainty is 2 % for Ih, 3 % for III, V and VI, and 7 % for VII. Only temperatures inside that form's accepted range are evaluated.

**How it fits:** Call [`melting_range`](#melting_range) to obtain the permitted temperatures first. [`sublimation_pressure`](#sublimation_pressure) gives the ice-to-vapor boundary instead.

**Languages:** Rust.

**Also in Ada:** `Ricemath_Helmholtz.Water_Melting.Melting_Pressure (Ice, T)`, `T` in K, result in Pa. An out-of-range or non-finite `T` gives an invalid-input error named `t`. Example: `Melting_Pressure (Ih, 264.362)` for `Long_Float` gives `9.85286851558591E+07` Pa; `Melting_Pressure (Ih, 300.0)` gives the error.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Method:** IAPWS R14-08(2011) melting-pressure equations.

### melting_range

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**More detail:** The result gives both included temperature endpoints for one ice melting equation. The method is a fixed [interval](https://en.wikipedia.org/wiki/Interval_(mathematics)) lookup selected by ice form, with no iterative solve. For ice VII, the upper limit is the highest temperature with measurements rather than the physical end of its melting curve.

**How it fits:** Use these limits before [`melting_pressure`](#melting_pressure). [`sublimation_pressure`](#sublimation_pressure) has its own fixed temperature interval.

**Languages:** Rust.

**Also in Ada:** `Melting_Range (Ice)` gives `(Lo, Hi)` in K. Example: `Melting_Range (Ih)` gives `251.165` and `273.16`.

**Also in Go:** (`MeltingRange`, an `IceForm` value in, `MeltingLimits{Lo, Hi}` in K out; an ice value outside the five forms gives an invalid-input error). The other Go water functions are not offered: Go has no water module, and `MeltingRange` stands alone as the range check. Example: `MeltingRange[float64](IceIh)` gives `Lo=251.165 Hi=273.16`.

**Inputs:** ice, one of Ih, III, V, VI, VII.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

**Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### sublimation_pressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**More detail:** The result gives the pressure where ice Ih and vapor coexist. The IAPWS [sublimation](https://en.wikipedia.org/wiki/Sublimation_(phase_transition)) method evaluates a sum of scaled-temperature powers and exponentiates it to recover pressure. Both temperature endpoints are included. It describes the ice-vapor boundary, not liquid-water boiling.

**How it fits:** Use [`melting_pressure`](#melting_pressure) for an ice-liquid boundary or [`saturation_t`](#saturation_t) for liquid-vapor balance with a caller fluid model.

**Languages:** Rust.

**Also in Ada:** `Sublimation_Pressure (T)`, `T` in K from 50 to 273.16, result in Pa; another `T` gives an invalid-input error named `t`. Example: `Sublimation_Pressure (250.0)` for `Long_Float` gives `7.60126695102464E+01` Pa.

**Inputs:** t in K, finite, from 50 K to 273.16 K.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

**Method:** IAPWS R14-08(2011) Eq. 6.

## Numbers with an uncertainty (Rust)

These helpers are for callers who want to carry a standard deviation with a number. The plain calls above do not need them. The functions that use them (`_u` forms) are listed here when they exist.

### Measured::new

**In plain words:** Makes a measured number from a value and its standard deviation.

**More detail:** The standard deviation is the usual [measure of spread](https://en.wikipedia.org/wiki/Standard_deviation) of a value. It must be zero or larger and finite. The value itself is not checked here.

**How it fits:** Use [`Measured::exact`](#measuredexact) for a value with no spread, and read the parts back with [`Measured::value`](#measuredvalue).

**Languages:** Rust.

**Inputs:** value, any number of the type; std_dev, zero or larger and finite, in the unit of the value.

**Result:** A measured number.

**It fails when:** A std_dev that is negative, infinite or NaN returns `BadStdDev`. The value is not checked here; the function that receives it checks its range.

**Method:** Checks std_dev and stores both numbers.

### Measured::exact

**In plain words:** Makes a measured number with no uncertainty.

**More detail:** A spread of zero marks an input as known [exactly](https://en.wikipedia.org/wiki/Standard_deviation). A result that uses only such inputs also has a spread of zero.

**How it fits:** It is the short form of [`Measured::new`](#measurednew) with a spread of zero.

**Languages:** Rust.

**Inputs:** value, any number of the type.

**Result:** A measured number with std_dev 0.

**It fails when:** It does not fail.

**Method:** Stores the value and std_dev 0.

### Measured::value

**In plain words:** Reads the value of a measured number.

**More detail:** The value is the [best estimate](https://en.wikipedia.org/wiki/Expected_value) of the quantity. It is the number a plain call would take. It is stored without change.

**How it fits:** The spread comes from [`Measured::std_dev`](#measuredstd_dev).

**Languages:** Rust.

**Inputs:** `self`, a measured number.

**Result:** The value.

**It fails when:** It does not fail.

**Method:** Returns the stored value.

### Measured::std_dev

**In plain words:** Reads the standard deviation of a measured number.

**More detail:** The [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) has the unit of the value. For a temperature it is a difference. It is stored without change.

**How it fits:** The best estimate comes from [`Measured::value`](#measuredvalue).

**Languages:** Rust.

**Inputs:** `self`, a measured number.

**Result:** The standard deviation, in the unit of the value.

**It fails when:** It does not fail.

**Method:** Returns the stored standard deviation.

### check_correlation

**In plain words:** Checks that a table of correlations between inputs is valid.

**More detail:** A valid table is a [correlation matrix](https://en.wikipedia.org/wiki/Correlation#Correlation_matrices). It is symmetric, has 1 on the diagonal and is positive semidefinite. The check uses a small tolerance for rounding.

**How it fits:** [`propagate`](#propagate) runs this check on any table it receives.

**Languages:** Rust.

**Inputs:** r, a square table with 1 on the diagonal, equal entries across the diagonal, and no entry outside -1 to 1.

**Result:** `Ok(())` when the table is valid.

**It fails when:** A table that is not symmetric, has a diagonal other than 1, or is not positive semidefinite returns `BadCorrelation`.

**Method:** Checks the entries, then runs a Cholesky factorisation with a small tolerance.

### propagate

**In plain words:** Combines the standard deviations of several inputs into the standard deviation of one result.

**More detail:** It uses the first-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). Without a table the inputs are independent. A spread of zero marks an exact input.

**How it fits:** It checks the table with [`check_correlation`](#check_correlation) before it sums.

**Languages:** Rust.

**Inputs:** gradient, the partial derivatives of the result with respect to each input; std_dev, one per input; corr, an optional correlation table (no table means independent inputs).

**Result:** The standard deviation of the result, in its unit.

**It fails when:** A std_dev that is negative, infinite or NaN returns `BadStdDev`; an invalid table returns `BadCorrelation`.

**Method:** The square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].

### melting_pressure_u

**In plain words:** Finds the melting pressure in Pa when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The pressure follows the equation of the chosen ice form (Ih, III, V, VI or VII). The curves of two ice forms meet at the corners 251.165 K, 256.164 K, 273.31 K and 355 K, but the caller picks the form, so no corner lies inside one call. With `t` plus or minus 2 standard deviations outside the range of the form, the result has the `near_limit` warning that names `t`.

**How it fits:** [`melting_pressure`](#melting_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `ice` is the plain ice form.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### melting_pressure_u_f32

**In plain words:** Finds the melting pressure in Pa when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The pressure follows the equation of the chosen ice form (Ih, III, V, VI or VII). The curves of two ice forms meet at the corners 251.165 K, 256.164 K, 273.31 K and 355 K, but the caller picks the form, so no corner lies inside one call. With `t` plus or minus 2 standard deviations outside the range of the form, the result has the `near_limit` warning that names `t`.

**How it fits:** [`melting_pressure`](#melting_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `ice` is the plain ice form.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### melting_pressure_propagate

**In plain words:** Finds the melting pressure in Pa and its full gradient from arrays of value and standard deviation of ice, t.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The pressure follows the equation of the chosen ice form (Ih, III, V, VI or VII). The curves of two ice forms meet at the corners 251.165 K, 256.164 K, 273.31 K and 355 K, but the caller picks the form, so no corner lies inside one call. With `t` plus or minus 2 standard deviations outside the range of the form, the result has the `near_limit` warning that names `t`.

**How it fits:** [`melting_pressure`](#melting_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of ice, t; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### sublimation_pressure_u

**In plain words:** Finds the sublimation pressure in Pa when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` plus or minus 2 standard deviations outside 50 K to 273.16 K, the result has the `near_limit` warning that names `t`. There is no corner and no jump.

**How it fits:** [`sublimation_pressure`](#sublimation_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### sublimation_pressure_u_f32

**In plain words:** Finds the sublimation pressure in Pa when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` plus or minus 2 standard deviations outside 50 K to 273.16 K, the result has the `near_limit` warning that names `t`.

**How it fits:** [`sublimation_pressure`](#sublimation_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### sublimation_pressure_propagate

**In plain words:** Finds the sublimation pressure in Pa and its full gradient from arrays of value and standard deviation of t.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` plus or minus 2 standard deviations outside 50 K to 273.16 K, the result has the `near_limit` warning that names `t`.

**How it fits:** [`sublimation_pressure`](#sublimation_pressure) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of t; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_u

**In plain words:** Finds the dynamic viscosity in Pa s when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_viscosity`](#water_viscosity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `rho`: a measured mass density in kg/m3.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_u_f32

**In plain words:** Finds the dynamic viscosity in Pa s when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_viscosity`](#water_viscosity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `rho`: a measured mass density in kg/m3.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_propagate

**In plain words:** Finds the dynamic viscosity in Pa s and its full gradient from arrays of value and standard deviation of t, rho.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_viscosity`](#water_viscosity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of t, rho; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_enhanced_u

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. Two corners give the `near_limit` warning when the nominal point is within 2 standard deviations: the clamp of the susceptibility difference at 0 (the slope is 0 on both sides) and the change of the formula of the enhancement integral at a correlation length of 0.3817016416 nm (the step is about 1e-17 of the value). At a corner the result uses the full gradient of the side with the larger standard deviation plus the step.

**How it fits:** [`water_viscosity_enhanced`](#water_viscosity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`, `rho`, `drho_dp` and `drho_dp_ref`: measured numbers.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_enhanced_u_f32

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. Two corners give the `near_limit` warning when the nominal point is within 2 standard deviations: the clamp of the susceptibility difference at 0 (the slope is 0 on both sides) and the change of the formula of the enhancement integral at a correlation length of 0.3817016416 nm (the step is about 1e-17 of the value). At a corner the result uses the full gradient of the side with the larger standard deviation plus the step.

**How it fits:** [`water_viscosity_enhanced`](#water_viscosity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`, `rho`, `drho_dp` and `drho_dp_ref`: measured numbers.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_viscosity_enhanced_propagate

**In plain words:** Finds the dynamic viscosity with the critical enhancement in Pa s and its full gradient from arrays of value and standard deviation of t, rho, drho_dp, drho_dp_ref.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. Two corners give the `near_limit` warning when the nominal point is within 2 standard deviations: the clamp of the susceptibility difference at 0 (the slope is 0 on both sides) and the change of the formula of the enhancement integral at a correlation length of 0.3817016416 nm (the step is about 1e-17 of the value). At a corner the result uses the full gradient of the side with the larger standard deviation plus the step.

**How it fits:** [`water_viscosity_enhanced`](#water_viscosity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of t, rho, drho_dp, drho_dp_ref; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_u

**In plain words:** Finds the thermal conductivity in W/(m K) when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_conductivity`](#water_conductivity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `rho`: a measured mass density in kg/m3.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_u_f32

**In plain words:** Finds the thermal conductivity in W/(m K) when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_conductivity`](#water_conductivity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`: a measured temperature in K; `rho`: a measured mass density in kg/m3.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_propagate

**In plain words:** Finds the thermal conductivity in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The formula has one piece. With `t` or `rho` plus or minus 2 standard deviations outside its range, the result has the `near_limit` warning that names it. There is no corner and no jump.

**How it fits:** [`water_conductivity`](#water_conductivity) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of t, rho; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_enhanced_u

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) when the inputs are measured numbers with a standard deviation.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The enhancement is set to 0 below `y = 1.2e-7`, which is a seam: the step is about 1.8e-10 of the value. When the step is at most 1 percent of the standard deviation it is a corner and the result has the `near_limit` warning with the standard deviation increased by the step; when it is larger it is a jump and the call returns `Unavailable`, because the function has one output. The clamp at `chi = 0` and `rho = 0` are corners with slope 0.

**How it fits:** [`water_conductivity_enhanced`](#water_conductivity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`, `rho` and the five measured numbers of a `WaterConductivityCriticalU`.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_enhanced_u_f32

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) when the inputs are measured numbers with a standard deviation. It works in `f32` and rounds once at the end.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The enhancement is set to 0 below `y = 1.2e-7`, which is a seam: the step is about 1.8e-10 of the value. When the step is at most 1 percent of the standard deviation it is a corner and the result has the `near_limit` warning with the standard deviation increased by the step; when it is larger it is a jump and the call returns `Unavailable`, because the function has one output. The clamp at `chi = 0` and `rho = 0` are corners with slope 0.

**How it fits:** [`water_conductivity_enhanced`](#water_conductivity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `t`, `rho` and the five measured numbers of a `WaterConductivityCriticalU`.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### water_conductivity_enhanced_propagate

**In plain words:** Finds the thermal conductivity with the critical enhancement in W/(m K) and its full gradient from arrays of value and standard deviation of t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref.

**More detail:** The value has the same bits as the plain result. The standard deviation follows the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the exact partial derivatives times the standard deviations, with the correlations of the table (none means independent). All inputs exact give a standard deviation of 0. The enhancement is set to 0 below `y = 1.2e-7`, which is a seam: the step is about 1.8e-10 of the value. When the step is at most 1 percent of the standard deviation it is a corner and the result has the `near_limit` warning with the standard deviation increased by the step; when it is larger it is a jump and the call returns `Unavailable`, because the function has one output. The clamp at `chi = 0` and `rho = 0` are corners with slope 0.

**How it fits:** [`water_conductivity_enhanced`](#water_conductivity_enhanced) is the plain call, with no change.

**Languages:** Rust.

**Inputs:** `x`: array of the values of t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref; `std_dev`: array of the standard deviations; `corr`: none or a table with 1 on the diagonal, symmetric and positive semidefinite.

**Result:** The value with its standard deviation and an optional warning, and the full gradient.

**It fails when:** The plain call fails, the standard deviation is negative, infinite or NaN (`BadStdDev`), the table is not valid (`BadCorrelation`), or a slope cannot be used (`Unavailable`).

**Method:** Exact derivative by the chain rule, then the propagation sum.

### WaterConductivityCriticalU::new_u

**In plain words:** Makes the record of the five measured numbers for [`water_conductivity_enhanced_u`](#water_conductivity_enhanced_u).

**More detail:** Each field is a measured number: a value and a [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation). The ranges are checked by the call that uses the record.

**How it fits:** It is the uncertain counterpart of the plain record that [`water_conductivity_enhanced`](#water_conductivity_enhanced) takes.

**Languages:** Rust.

**Inputs:** `cp`, `cv`, `viscosity`, `drho_dp` and `drho_dp_ref`, each a measured number.

**Result:** The record.

**It fails when:** It does not fail.

**Method:** Stores the five numbers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

