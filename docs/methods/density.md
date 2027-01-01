# Methods of the density module

Source file: `src/density.rs`. Symbols: `delta = rho / rho_red`, `tau = t_red / T`, `R` gas constant,
`alphar` the residual part of the reduced Helmholtz energy. Both functions have no complete source:
they are in `docs/missing-citations.txt`.

## density_pt

What it calculates: the density in mol/m^3 at pressure `p` (Pa) and temperature `T` (K) for the asked
phase (`Liquid`, `Vapor` or `Stable`). Equation: `p(T, rho) = rho R T (1 + delta alphar_d)`, solved for
`rho` with `dp/drho = R T (1 + 2 delta alphar_d + delta^2 alphar_dd) > 0` (mechanically stable root).

Steps that the code does: check the fluid, then `p` and `T` finite and greater than 0. Newton's method
on `f(rho) = p(T, rho) - p` with the slope above, at most 200 steps per branch. Stop when
`|step| <= 4 eps rho`, or when `|step| <= 1024 eps rho` and the step did not shrink. A slope `<= 0`, or a
new `rho <= 0` or `> rho_max`, means no root on that branch. The vapor branch starts at the ideal-gas
density `p / (R T)`. The liquid branch starts at `rho_max` and exists only when `f(rho_max) >= 0`. `Vapor`
returns the vapor root, else the liquid root; `Liquid` the other way round. `Stable` with two roots takes
the root with the smaller `k = delta alphar_d + alphar + ln(delta)` (the Gibbs energy over `R T` up to a
function of `T`), the vapor root on a tie (`|rho_l - rho_v| <= 1024 eps rho_l`). No root: `Error::NoValue`.
Errors: `InvalidInput` for the fluid, `p`, `T`.
Source: Newton's method (textbook numerics). No source was read.

## spinodal_densities

What it calculates: the least and the greatest density, in mol/m^3, where `dp/drho` changes sign at
temperature `T`. Steps: check the fluid and `T`. Scan 512 logarithmic intervals from each end of
`[rho_max 2^-40, rho_max]` for a sign change of `dp/drho`, then bisect each first sign change to
`4 eps rho` (at most 200 steps). The cost is at most 1426 residual evaluations. Errors: `NoValue` when no
root is bracketed or a value is not finite; `NoConvergence` when bisection takes more than 200 steps.
Source: bisection (textbook numerics). No source was read.

## Scalar forms with uncertainty

### density_pt_u

The value is obtained directly from `density_pt`, retaining its bits. The fluid or fit coefficients and search settings are exact caller inputs. The measured scalar arguments are independent; their variances combine as `s² = sum (df/dx_i s_i)²`. Central differences check left and right slopes and two widths before accepting a finite derivative, and use one side at a domain boundary. A failed plain call or unresolved slope returns `Unavailable`. A two-standard-deviation probe outside the domain adds `NearLimit`. This propagates measurement uncertainty in the stated inputs, not model-parameter covariance. Precision: f64.

