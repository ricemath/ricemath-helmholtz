# ricemath-helmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you work out how a liquid or gas behaves.
You give it a model for one substance, such as a refrigerant.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

## Words to know

- **Fluid:** a liquid or a gas made of one substance here.
- **Model:** numbers and rules that describe a substance.
- **Coefficient:** a number that sets part of a model.
- **Term:** one contribution to a sum in a model.
- **Equation of state:** a model that links temperature, pressure and density.
- **Mole (mol):** a unit that counts a fixed large number of molecules.
- **Molar:** measured per mole, rather than per kilogram.
- **Density:** the amount of substance per unit of space, in mol/m³ here.
- **Temperature:** how hot a substance is, in kelvin (K) here.
- **Pressure:** force per unit of area, in pascals (Pa) here.
- **Energy:** the capacity to transfer heat or do work, in joules (J).
- **Enthalpy:** stored energy plus the energy associated with pressure and volume, in J/mol here.
- **Entropy:** a measure of how energy is spread, in J/(mol K) here.
- **Heat capacity:** heat needed for a unit rise in temperature, in J/(mol K) here.
- **Helmholtz energy:** energy available to do work at fixed temperature and volume.
- **Gibbs energy:** energy available to do work at fixed temperature and pressure.
- **Ideal gas:** a model gas with no interactions between molecules.
- **Residual:** the part of a model that adds the effects of molecular interactions.
- **Reduced:** divided by a reference value so that the result has no unit.
- **Derivative or slope:** the rate at which one value changes as an input changes.
- **Partial derivative:** a derivative with other inputs held fixed.
- **Phase:** a form of matter, such as liquid or vapor.
- **Saturation or coexistence:** conditions where liquid and vapor can remain together in balance.
- **Critical point:** the temperature and pressure where the liquid and vapor become indistinguishable.
- **Supercritical:** above both the model's critical temperature and pressure in the phase labels here.
- **Stable:** the available state with the lowest Gibbs energy; mechanical stability alone means pressure rises with density.
- **Flash:** a calculation that finds the state and, where supported, the liquid and vapor amounts.
- **Quality:** the fraction of moles in the vapor phase, from zero for liquid to one for vapor.
- **Ancillary fit:** a short model fitted to data, often used to start a more detailed calculation.
- **Virial coefficient:** a correction to ideal-gas behavior at low density.
- **Boyle temperature:** a temperature where the first low-density correction is zero.
- **Joule-Thomson coefficient:** the temperature response to a pressure change at fixed enthalpy.
- **Compressibility:** how much density changes with pressure.
- **Thermal expansion:** how much volume changes with temperature.
- **Fugacity coefficient:** a measure of departure from ideal-gas behavior used in phase balance.
- **Surface tension:** force per length at a liquid surface, in newtons per metre (N/m).
- **Spinodal:** a density where a uniform state's pressure slope reaches zero.
- **Gaussian:** a bell-shaped contribution to a model.
- **Non-analytic:** a contribution designed for the sharp behavior near a critical point.
- **Planck-Einstein term:** a model contribution that describes molecular energy modes.
- **Hyperbolic sine and cosine:** two mathematical functions used in some ideal-gas models.
- **Logarithm:** the inverse of raising a fixed base to a power; natural logarithms use the base e.
- **Exponential:** the function that raises e to a power.
- **Finite:** neither infinite nor NaN, which means “not a number.”
- **Floating-point number:** a number stored with limited precision; Rust uses `f32` for 32 bits and `f64` for 64 bits.
- **Bracket:** two limits that contain a solution with opposite signs of the error at the limits, or a solution at a limit.
- **Converge:** approach a solution closely enough to meet the solver's stop rule.
- **Newton method:** improve an estimate with the local slope of the error.
- **Bisection:** repeatedly halve a bracket to locate a solution.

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

