# Methods of the ideal module

Source file: `src/ideal.rs`. `alpha0` is the ideal-gas part of the reduced Helmholtz energy.

## alpha0

What it calculates: `alpha0` and its six partial derivatives (type `Derivs`) at `(delta, tau)`.
Equation: `alpha0 = ln(delta) + a1 + a2 tau + c ln(tau) + sum n tau^t + sum v ln(1 - exp(-theta tau))`.
Steps that the code does, in this order:
`a = ln(delta) + a1 + a2 tau + c ln(tau)`, `a_t = a2 + c / tau`, `a_tt = -c / tau^2`; for each power term
`p = n tau^t`, `a += p`, `a_t += t p / tau`, `a_tt += t (t - 1) p / tau^2`; for each Planck-Einstein term
`x = theta tau`, `q = exp(-x)`, `m = expm1(-x)`, `l = ln(-m)` when `x <= ln 2`, else `ln_1p(-q)`,
`a += v l`, `a_t += v theta q / (-m)`, `a_tt -= v theta^2 q / m^2`; then `a_d = 1 / delta`,
`a_dd = -1 / delta^2`, `a_dt = 0`. The forms with `q` and `m` stay finite for every `x > 0`.
Range: `delta > 0`, `tau > 0`; a result that is not finite is `NoValue`.
Source: the form is named in spec/ideal.yaml with Span (2000) as background. The book was not read, so
the function is in `docs/missing-citations.txt`.

## sinh_cosh_terms

What it calculates: the contribution of generalized terms
`sum v ln(sinh(theta tau)) - sum v ln(cosh(theta tau))` and its derivatives in `tau`; the derivatives in
`delta` are 0. Steps: check each `v` finite and `theta` finite and greater than 0 (sinh terms, then cosh
terms), then `tau > 0`; sum in slice order; error `NoValue` when a result is not finite.
Derivation. Let `x = theta tau`, `q = exp(-2x)`, `m = expm1(-2x) = q - 1`. Then
`sinh x = exp(x) (1 - q) / 2`, so `ln sinh x = x + ln(1 - q) - ln 2`, and `ln(1 - q) = ln(-m)` for
`2x <= ln 2`, else `ln_1p(-q)` (no cancellation). `cosh x = exp(x) (1 + q) / 2`, so
`ln cosh x = x + ln_1p(q) - ln 2`. Derivatives with respect to `tau`: `d/dtau ln sinh x = theta coth x`
with `coth x = (1 + q) / (1 - q) = (1 + q) / (-m)`; `d2/dtau2 ln sinh x = -theta^2 / sinh^2 x`
`= -4 theta^2 q / (1 - q)^2 = -4 theta^2 q / m^2`. `d/dtau ln cosh x = theta tanh x`,
`tanh x = (1 - q) / (1 + q) = (-m) / (1 + q)`; `d2/dtau2 ln cosh x = theta^2 / cosh^2 x
= 4 theta^2 q / (1 + q)^2`. With the signs `+v` (sinh) and `-v` (cosh), the code adds
`v theta (1 + q) / (-m)` and `-v theta (-m) / (1 + q)` to `a_t`, and `-4 v theta^2 q / m^2` and
`-4 v theta^2 q / (1 + q)^2` to `a_tt`. No positive exponential is formed, so nothing overflows.
