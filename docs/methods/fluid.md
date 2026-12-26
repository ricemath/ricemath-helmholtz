# Methods of the fluid module

Source file: `src/fluid.rs`. The types hold caller data; the functions here are plain helpers.

## Derivs accessors

`Derivs<T>` holds `alpha` and its six partial derivatives in the order `a`, `a_d` (`d/d delta`),
`a_t` (`d/d tau`), `a_dd`, `a_dt`, `a_tt`. `zero()` gives all six as 0. `plus(other)` adds field by field.
`to_array()` gives `[a, a_d, a_t, a_dd, a_dt, a_tt]`. These are definitions; no calculation beyond the sum
of equal fields. The partial derivatives of a sum of terms are the sums of the partial derivatives
(linearity of the derivative), which is why `plus` is the right way to join term groups.

## Ideal::check

Checks the ideal-gas data: `a1`, `a2`, `c` finite; each power term has `n` and `t` finite; each
Planck-Einstein term has `v` finite and `theta` finite and greater than 0. The first bad field gives
`Error::InvalidInput` with its name. Definition of the valid range of the data.

## Residual::check

Checks the residual terms in the order power, Gaussian, non-analytic, with the checks of the residual
module (`check_power_terms`, `check_gauss_terms`, `check_nonanalytic_terms`). The first bad field gives
`Error::InvalidInput`.

## Fluid::check

Checks, in this order: `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`
each finite and greater than 0; `rho_max > rho_crit`; then `Ideal::check`; then `Residual::check`.
The first failure is returned as `Error::InvalidInput` with the name of the field.
