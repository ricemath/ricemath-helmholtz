# Methods of the ancillary module

Source file: `src/ancillary.rs`. An ancillary equation is a fit that the caller supplies as terms
`(n, t)` (`AncillaryTerm`). The module gives start values for the saturation solvers. It is not the
equation of state. Symbols: `T` temperature in K, `Tc` = `t_crit` in K, `theta = (Tc - T) / Tc`,
`S = sum n theta^t` (terms in slice order from 0), `S1 = sum n t theta^(t-1)`.
The term exponent `t` is not a temperature.

Common steps of all value and slope functions (shared routine `sum_of_powers`): check every term
(`n` finite, `t` finite and greater than 0), then `t_crit`, then the critical value (`p_crit` or
`rho_crit`), then `0 < T <= Tc`; compute `theta` as `(Tc - T) / Tc` (this keeps the digits near `Tc`);
sum the terms in slice order with `powf`. A result that is not finite is `Error::NoValue`.
An invalid input is `Error::InvalidInput` with the name of the first bad field.

## ancillary_pressure

What it calculates: the vapor pressure in Pa. Equation: `p = p_crit exp((Tc / T) S)` (that is
`ln(p / p_crit) = (Tc / T) S`). Range: `0 < T <= Tc`, `p_crit > 0` in Pa. This is a definition of the
fit form that the function evaluates; the coefficients are the caller's. The form is not claimed to come
from a paper.

## ancillary_liquid_density

The saturated liquid density in mol/m^3: `rho_l = rho_crit (1 + S)`. Same checks, with `rho_crit` in
mol/m^3. A definition of the fit form.

## ancillary_vapor_density

The saturated vapor density in mol/m^3: `rho_v = rho_crit exp(S)`. Same checks. A definition of the fit
form.

## surface_tension

The surface tension in N/m: `sigma = S`. The critical value is the constant 1 (no `x_crit` argument).
A definition of the fit form.

## ancillary_pressure_dt

The slope `dp/dT` in Pa/K. Derivation. Start from `p = p_crit exp(g)` with `g = (Tc / T) S` and
`theta = (Tc - T) / Tc`, so `d theta / dT = -1 / Tc`. Then `dS/dT = -S1 / Tc` by the chain rule on each
term `n theta^t` (`d/d theta = n t theta^(t-1)`). The product rule gives
`dg/dT = (Tc / T) (dS/dT) - (Tc / T^2) S = (Tc / T) (-S1 / Tc - S / T)`. Since `dp/dT = p dg/dT`:
`dp/dT = p (Tc / T) (-S1 / Tc - S / T)`. The code computes `p`, `S` and `S1` in that form.

## ancillary_liquid_density_dt

Derivation. `rho_l = rho_crit (1 + S)` and `dS/dT = -S1 / Tc` (see above), so
`d rho_l / dT = -rho_crit S1 / Tc` in mol/(m^3 K).

## ancillary_vapor_density_dt

Derivation. `rho_v = rho_crit exp(S)`, so `d rho_v / dT = rho_v dS/dT = -rho_crit exp(S) S1 / Tc`
in mol/(m^3 K).

## surface_tension_dt

Derivation. `sigma = S`, so `d sigma / dT = -S1 / Tc` in N/(m K).

The `_u`, `_u_f32` and `_propagate` forms of these eight functions have the entry kind same-as: they
evaluate the plain function with uncertain inputs and add no method of their own.
