# Methods of the saturation module

Source file: `src/saturation.rs`. `t` in K, `p` in Pa, densities in mol/m^3.

## saturation_t

What it calculates: the pressure and the two densities of vapor-liquid equilibrium at temperature `T`.
Equations: equal pressure and equal Gibbs energy of the two phases. With `delta = rho / rho_red`,
`tau = t_red / T`, `x1 = delta alphar_d`: `J = delta (1 + x1)` (the pressure over `R T rho_red`) and
`K = x1 + alphar + ln(delta)` (the Gibbs energy over `R T`, up to a function of `T`); the equilibrium is
`J_l = J_v`, `K_l = K_v`.
Steps that the code does: check the fluid, `0 < T < t_crit`, `rho_l0 > 0`, `0 < rho_v0 < rho_l0`.
Newton's method on `(delta_l, delta_v)`: at each `delta`, `J`, `K`, `Jd = 1 + 2 x1 + delta^2 alphar_dd` and
`Kd = 2 alphar_d + delta alphar_dd + 1 / delta`. Each step solves the 2 x 2 system with
`det = Jd_v Kd_l - Jd_l Kd_v`, `dk = K_v - K_l`, `dj = J_v - J_l`,
`sl = (dk Jd_v - dj Kd_v) / det`, `sv = (dk Jd_l - dj Kd_l) / det`, and adds `sl`, `sv`. A result with
not `delta_l > delta_v > 0` or not finite is `NoConvergence`. Stop when the relative step
`e <= 4 eps`, or `e <= 1024 eps` and `e` did not shrink; at most 100 steps. If
`delta_l - delta_v <= 2^-20 delta_l` (the trivial solution): `NoConvergence`. Then
`p = rho_v R T (1 + x1 at delta_v)`.
Source: the method of Akasaka (2008), as the seed author recalled it. The paper was not read; the function
is in `docs/missing-citations.txt`.

## vaporization

What it calculates: `dh = h_v - h_l` (J/mol), `ds = s_v - s_l` (J/(mol K)) and the Clapeyron slope
`dp/dT` (Pa/K) on the saturation line. Steps: `saturation_t`, then `state` at `rho_l` and `rho_v`;
`dh`, `ds` as differences; `dp_dt = dh / (T (1 / rho_v - 1 / rho_l))`. `NoValue` when an output is not
finite. Derivation. On the saturation line the Gibbs energies are equal, `g_l(T, p) = g_v(T, p)`, along the
whole line, so `dg_l = dg_v`. With `dg = -s dT + v dp` (molar, `v = 1 / rho`) this gives
`-s_l dT + v_l dp = -s_v dT + v_v dp`, so `dp/dT = (s_v - s_l) / (v_v - v_l)`. At equal `g` and `T`,
`h = g + T s`, so `h_v - h_l = T (s_v - s_l)`, and `dp/dT = dh / (T (v_v - v_l))`.

## saturation_slopes

What it calculates: along the saturation line, `drho_l/dT`, `drho_v/dT`, `dh_l/dT`, `dh_v/dT` and
`c_sat = T ds/dT` of each phase. Steps: `vaporization` gives `D = dp/dT`; for each phase, `state` at the
saturated density gives `cv`, `dp_dt` (`p_T`) and `dp_drho` (`p_rho`); then
`drho = (D - p_T) / p_rho`, `dh = cv + p_T / rho + (p_rho / rho - T p_T / rho^2) drho`,
`c_sat = cv - T p_T / rho^2 drho`. Derivation. Along the line `p(T, rho(T)) = p_sat(T)`, so
`p_T + p_rho drho/dT = D`, which gives `drho`. For `h = u + p / rho` at fixed `rho`:
`(dh/dT)_rho = cv + p_T / rho`, using `(du/dT)_rho = cv`. At fixed `T`:
`(du/drho)_T = (p - T p_T) / rho^2`, so `(dh/drho)_T = (p - T p_T) / rho^2 + p_rho / rho - p / rho^2
= p_rho / rho - T p_T / rho^2`. The total derivative `dh/dT = (dh/dT)_rho + (dh/drho)_T drho/dT` is the code's
formula. For the entropy, `(ds/dT)_rho = cv / T` and the Maxwell relation gives `(ds/drho)_T = -p_T / rho^2`,
so `T ds/dT = cv - T p_T / rho^2 drho/dT`. `NoValue` when an output is not finite.
