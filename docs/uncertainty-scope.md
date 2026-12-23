# Uncertainty scope of the public functions

This page lists every public function of `src/`. A function is *in scope* when it takes real numbers
(`f64` or `f32`) and returns a number or a small record of numbers. The others have a reason.
It is made by `tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 digits). Do not edit it by hand.

## Functions

| function | scope | reason or input limits | seams |
|---|---|---|---|
| `alpha0` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `alphar` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `ancillary_liquid_density` | in scope | terms checked; t_crit > 0; rho_crit > 0; 0 < t < t_crit | none: one formula; the edge t = t_crit is a domain limit |
| `ancillary_liquid_density_batch` | not in scope | batch function (arrays in, array out) | - |
| `ancillary_liquid_density_dt` | in scope | as ancillary_liquid_density | none: one formula |
| `ancillary_pressure` | in scope | terms checked; t_crit > 0; p_crit > 0; 0 < t < t_crit | none: one formula; the edge t = t_crit is a domain limit, not a seam |
| `ancillary_pressure_dt` | in scope | as ancillary_pressure | none: one formula |
| `ancillary_temperature` | not in scope | takes arrays of terms or components; no single real-number input list and finds a root (callback-free, but the term array is an input) | - |
| `ancillary_vapor_density` | in scope | terms checked; t_crit > 0; rho_crit > 0; 0 < t < t_crit | none: one formula; the edge t = t_crit is a domain limit |
| `ancillary_vapor_density_dt` | in scope | as ancillary_vapor_density | none: one formula |
| `batch_kernel` | not in scope | exact function: returns constants or a text, no input value | - |
| `boyle_temperature` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `check` | not in scope | helper of a record type (constructor, sum, check, array conversion) or of the build; no physical value | - |
| `critical_point` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `density_pt` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `departure` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `double_exp_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `flash_ph` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `flash_pq` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `flash_ps` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `flash_pt` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `flash_tq` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `flash_trho` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `force_scalar_kernel` | not in scope | batch function (arrays in, array out) switch for the SIMD kernel; returns nothing | - |
| `gauss_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `gerg_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `joule_thomson_inversion_zero_density` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `joule_thomson_zero_density` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `melting_pressure` | in scope | t finite and inside melting_range of the ice form | M1 to M4 |
| `melting_range` | not in scope | exact function: returns constants or a text, no input value (returns the fixed limits of an ice form) | - |
| `mixture_alpha` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `mixture_alpha_departure` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `nonanalytic_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `plus` | not in scope | helper of a record type (constructor, sum, check, array conversion) or of the build; no physical value | - |
| `power_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `reducing_gerg` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `reducing_lj` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `saturation_p` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `saturation_p_from_ancillary` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `saturation_slopes` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `saturation_t` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `saturation_t_from_ancillary` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `saturation_t_from_spinodal` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `sinh_cosh_terms` | not in scope | takes arrays of terms or components; no single real-number input list | - |
| `spinodal_densities` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `state` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `state_derived` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `sublimation_pressure` | in scope | 50 K <= t <= 273.16 K | none: one formula |
| `surface_tension` | in scope | terms checked; t_crit > 0; 0 < t < t_crit | none: one formula; the edge t = t_crit is a domain limit |
| `surface_tension_batch` | not in scope | batch function (arrays in, array out) | - |
| `surface_tension_dt` | in scope | as surface_tension | none: one formula |
| `to_array` | not in scope | helper of a record type (constructor, sum, check, array conversion) or of the build; no physical value | - |
| `vaporization` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `virial_b` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `virial_b_dt` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `virial_c` | not in scope | takes a fluid record (slices of terms) and solves an equation of state; seams depend on the caller's data | - |
| `water_conductivity` | in scope | t > 0 K finite; rho >= 0 kg/m3 finite | none: one formula |
| `water_conductivity_enhanced` | in scope | t > 0; rho >= 0; cp > 0; cv > 0 and cv <= cp; viscosity > 0; drho_dp >= 0; drho_dp_ref >= 0 | S2, S3, S4 |
| `water_viscosity` | in scope | t > 0 K finite; rho >= 0 kg/m3 finite | none: one formula |
| `water_viscosity_enhanced` | in scope | t > 0; rho >= 0; drho_dp >= 0; drho_dp_ref >= 0 | S1, S2 |
| `zero` | not in scope | helper of a record type (constructor, sum, check, array conversion) or of the build; no physical value | - |

A seam is a place where the formula, a table row, a clamp or a regime changes. Rule: the result is a
*corner* when the step of the value is at most 1 % of the std_dev that the caller can expect, else a *jump*.
Typical std_dev used here: 1 % of the value, so the step limit is 1e-4 of the value (relative).

## Seams

| id | function | seam | relative step | slope left \| slope right | result |
|---|---|---|---|---|---|
| M1 | `melting_pressure` | ice curve change Ih / III at t = 251.165 K (each curve at its own limit) | 2.71392e-6 | -7.37266e+6 Pa/K | 1.49445e+7 Pa/K | corner |
| M2 | `melting_pressure` | ice curve change III / V at t = 256.164 K (each curve at its own limit) | 4.48609e-8 | 4.78037e+7 Pa/K | 1.29805e+7 Pa/K | corner |
| M3 | `melting_pressure` | ice curve change V / VI at t = 273.31 K (each curve at its own limit) | 1.03197e-6 | 2.04293e+7 Pa/K | 1.14395e+7 Pa/K | corner |
| M4 | `melting_pressure` | ice curve change VI / VII at t = 355.0 K (each curve at its own limit) | 1.01857e-6 | 2.9327e+7 Pa/K | 1.25415e+7 Pa/K | corner |
| S1 | `water_viscosity_enhanced` | formula change of y(xi) at xi = 0.3817016416 nm (series below, closed form above); value factor exp(0.068 y) | 1.02263e-17 | 0.000124402 per nm | 0.000127424 per nm | corner |
| S2 | `water_viscosity_enhanced, water_conductivity_enhanced` | clamp chi <= 0 gives xi = 0 (no enhancement); xi grows as chi^0.508 above 0, so the factor exp(0.068 y) has y ~ xi^5 and the slope at chi = 0 is 0 on both sides | 0.0 | 0 | 0 (the factor and the slope are continuous) | corner |
| S3 | `water_conductivity_enhanced` | enhancement set to 0 for y < 1.2e-7 (example t = 450 K, rho = 800 kg/m3, cp = 4200, cv = 4000, mu = 1e-3 Pa s; base 0.6 W/(m K) assumed) | 1.78023e-10 | 0 | 0.000890115 W/(m K) per unit y | corner |
| S4 | `water_conductivity_enhanced` | rho = 0 returns the base value (xi = 0); same limit as S2 for rho -> 0 because r -> 0 scales the enhancement to 0 | 0.0 | 0 | 0 | corner |

Step limit: 0.0001 (relative). Seam rows M1 to M4 compare the two curves at the shared limit.
Functions with a fluid record are not read here; their seams (phase, regime, solver clamps) are a
later row, because they depend on the fluid data of the caller.
