# Methods of the saturation_p module

Source file: `src/saturation_p.rs`. `p` in Pa, `t` in K, densities in mol/m^3.

## saturation_p

What it calculates: the saturation temperature and the two densities at pressure `p`. Unknowns
`x = (T, rho_l, rho_v)`. Equations: `p(T, rho_l) = p`, `p(T, rho_v) = p`, `K(T, rho_l) = K(T, rho_v)`, where
`K = delta alphar_d + alphar + ln(delta)` (the Gibbs energy over `R T` up to a function of `T`).
Steps: check the fluid, `0 < p < p_crit`, `0 < t0 < t_crit`, `rho_l0 > 0`, `0 < rho_v0 < rho_l0`.
Newton's method, at most 100 steps. Residual `f = [-(pp_l / p - 1), -(pp_v / p - 1), -(K_l - K_v)]`, with the
Jacobian rows scaled by `1 / p` for the two pressure equations. The 3 x 3 system is solved by Cramer's
rule (`s_j = det3(m with column j replaced by f) / det3(m)`). Step halving: `lam = 1`, up to 30 halvings,
accept `x + lam s` only when `0 < T < t_crit` and `rho_l > rho_v > 0`; else `NoConvergence`. Stop when the
relative step is `<= 4 eps`, or `<= 1024 eps` and did not shrink. After 100 steps: `NoConvergence`.
Source: Newton's method (textbook numerics). No source was read; the function is in
`docs/missing-citations.txt`.

## ancillary_temperature

What it calculates: the temperature, in K, where the ancillary pressure equals `p`, on `[t_min, t_crit]`.
Definition: the root `T` of `ln(ancillary_pressure(T) / p) = 0`. Steps: check the terms and critical
constants as `ancillary_pressure`, `0 < t_min < t_crit`, `0 < p < p_crit`. If `p` is below the pressure at
`t_min`: `NoValue`; if equal: `t_min`. Bisection with `mid = lo + (hi - lo) / 2`; stop when the residual is 0
or the width is `<= 4 eps mid`; at most 200 halvings, then `NoConvergence`. The fit must increase with `T`.

## saturation_p_from_ancillary

A composition. Steps: `T0 = ancillary_temperature(...)` with the pressure fit; `rho_l0` and `rho_v0` from
the liquid and vapor density fits at `T0`; then `saturation_p(fluid, p, T0, rho_l0, rho_v0)`. Errors of
these steps pass on, in this order. Definition of the composition; the numerics are in the sections above.

## Scalar forms with uncertainty

### ancillary_temperature_u

The value is obtained directly from `ancillary_temperature`, retaining its bits. The fluid or fit coefficients and search settings are exact caller inputs. The measured scalar arguments are independent; their variances combine as `s² = sum (df/dx_i s_i)²`. Central differences check left and right slopes and two widths before accepting a finite derivative, and use one side at a domain boundary. A failed plain call or unresolved slope returns `Unavailable`. A two-standard-deviation probe outside the domain adds `NearLimit`. This propagates measurement uncertainty in the stated inputs, not model-parameter covariance. Precision: f64.

