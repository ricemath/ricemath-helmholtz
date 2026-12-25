# Methods of the residual module

Source file: `src/residual.rs`. All functions accept `delta >= 0` (the limit at 0 is needed by the virial
coefficients) and need `tau > 0`. A sum over a slice runs in slice order from 0. Result type `Derivs`
with `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. The first bad field of a term is `Error::InvalidInput`;
a result that is not finite is `Error::NoValue`.

## power_terms

What it calculates: the polynomial and exponential terms `n delta^d tau^t exp(-gamma delta^l)` (with
`l = 0` meaning no exponential) and their derivatives. Steps for each term, in the expanded form that is
valid at `delta = 0`: `l = 0`: `g = 0`, `h = 0`, `e = 1`; `l >= 1`: `dl = gamma delta^l`, `g = l dl`,
`h = l gamma delta^(l-1)`, `e = exp(-dl)`. `c = n tau^t e`, `dd = delta^d`, `dd1 = delta^(d-1)`,
`a = c dd`, `a_d = c (d dd1 - dd h)`, `a_dd = c (d2 + dd1 h (g - (2d - 1 + l)))` with
`d2 = d (d - 1) delta^(d-2)` for `d >= 2`, else 0; `a_t = t a / tau`, `a_dt = t a_d / tau`,
`a_tt = t (t - 1) a / tau^2`.
Source: the term form as recalled by the seed author (spec/residual.yaml). Span and Wagner (2003) was not
read; the function is in `docs/missing-citations.txt`.

## gauss_terms

The terms `n delta^d tau^t exp(-eta (delta - eps)^2 - beta (tau - gamma)^2)`. With `de = delta - eps`,
`tg = tau - gamma`, `c = n tau^t exp(-eta de^2 - beta tg^2)`: `a = c delta^d`,
`a_d = c (d delta^(d-1) - 2 eta de delta^d)`,
`a_dd = c (d2 - 4 eta d de delta^(d-1) + (4 eta^2 de^2 - 2 eta) delta^d)`, `f = t / tau - 2 beta tg`,
`a_t = a f`, `a_dt = a_d f`, `a_tt = a (f^2 - t / tau^2 - 2 beta)`.
Source: as for `power_terms`; the paper was not read.

## nonanalytic_terms

The non-analytic terms of the water formulation: with `u = (delta - 1)^2`, `theta = (1 - tau) + A u^(1/(2 beta))`,
`Dl = theta^2 + B u^a`, `psi = exp(-C u - D (tau - 1)^2)`, the term is `n Dl^b delta psi`. The code computes
the derivatives of `Dl`, `Dl^b` and `psi` and combines them with the product rule (the formulas are in the
module doc of `src/residual.rs`). The rules `a >= 1` and `beta <= 1/2` keep every power of `u`
non-negative, so the forms are finite at `delta = 1`. `Dl = 0` only at `delta = 1`, `tau = 1`: then
`Error::NoValue`.
Source: the form as recalled (spec/residual.yaml). Wagner and Pruss (2002) was not read; the function is in
`docs/missing-citations.txt`.

## alphar

`alphar = (power + gauss) + nonanalytic`, field by field, each group from the functions above, in this
order of addition. A definition of the sum; the order is the one that the fixture tolerances were measured
for. Errors of the groups pass on.

## double_exp_terms

The terms `n delta^d tau^t exp(-gd delta^ld) exp(-gt tau^lt)`. Checks: `n`, `t` finite; `d`, `ld` in
`1..=64`; `lt` greater than 0; `gd`, `gt` finite and greater than 0; then `delta`, `tau`. An empty slice
gives zeros. Derivation. The term is a product `n D(delta) G(tau)` with `D = delta^d exp(-gd delta^ld)` and
`G = tau^t exp(-gt tau^lt)`; the partial derivatives of a product of functions of independent variables
are products: `a = n D G`, `a_d = n D' G`, `a_dd = n D'' G`, `a_t = n D G'`, `a_dt = n D' G'`,
`a_tt = n D G''`. The density factor is computed with the expanded power-term method with `t = 0` and
`l = ld`, `gamma = gd`, so `D` and its derivatives are right at `delta = 0`. For `G`, let
`u = t / tau - gt lt tau^(lt-1)`; then `G' = G u` and, by the product rule on `G u`,
`G'' = G (u^2 + u')` with `u' = -t / tau^2 - gt lt (lt - 1) tau^(lt-2)`, which is the code's
`g (u^2 - t / tau^2 - gt lt (lt - 1) tau^(lt-2))`.
