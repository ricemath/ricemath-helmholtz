# Methods of the flash module

Source file: `src/flash.rs`. `x` is the vapor quality: the mole fraction of vapor (the code uses molar
quantities).

## flash_pt

What it calculates: the stable density, the phase label and the full state at `(p, T)`. Steps:
check the fluid, `p > 0`, `T > 0`; `rho = density_pt(fluid, p, T, Stable)`; `state(fluid, T, rho)`;
label: `Supercritical` when `T > t_crit` and `p > p_crit`, else `Liquid` when `rho > rho_crit`, else
`Vapor`. On the saturation line the result is the vapor root (the tie rule of `density_pt`). No two-phase
state is formed. This is a definition of the flash and the label rule; the numerics are in the sections of
`density_pt` and `state`.

## flash_ph

What it calculates: the temperature, density and quality at pressure `p` and molar enthalpy `h`, inside
the temperature bracket `[t_lo, t_hi]`. Steps (shared routine `flash_px`): check the fluid, `p > 0`,
the target finite, `t_lo > 0`, `t_hi > t_lo`. Coexistence search: when `p < p_crit` and `t_lo < t_crit`,
take 64 equally spaced temperatures from `t_lo` to `min(t_hi, t_crit)`, form the liquid and vapor roots of
`density_pt`, skip those that are the same root, and call `saturation_p` with them; accept the first
solution with `t_lo <= T <= t_hi`, `rho_l <= rho_max` and distinct densities. If the target lies between
the liquid and the vapor value (within `1024 eps (|l| + |v|)`), the quality is `(target - l) / (v - l)`
(0 or 1 at the ends) and the density `1 / ((1 - x) / rho_l + x / rho_v)`. Otherwise bisect on `T`
(at most 200 steps) for `h(T, rho_stable(p, T)) - target = 0`, with sign change required at the ends
(`NoValue` when there is none, `NoConvergence` when the steps run out); the quality is then `None`.
Source: bisection and the lever rule (textbook). No source was read.

## flash_ps

The same routine as `flash_ph` with the molar entropy `s` as the target property.

## flash_tq

What it calculates: the two-phase state at `T` and quality `x`. Steps: check the fluid, `T > 0`,
`x` in `[0, 1]`; `saturation_t` for `p, rho_l, rho_v`; `state` at each end. Derivation. Molar volume,
energy, enthalpy and entropy are extensive. For a mixture with vapor mole fraction `x`:
`1 / rho = (1 - x) / rho_l + x / rho_v` and `y = y_l + x (y_v - y_l)` for `y` in `u, h, s`.
Range: `T < t_crit` (else the saturation error).

## flash_pq

The same, with `saturation_p` in place of `saturation_t`: the temperature and the densities come from the
solver; the mixing is the one of `flash_tq`. Range: `p < p_crit`.

## flash_trho

What it calculates: the state at `(T, rho)` that splits inside the dome. Steps: check the fluid, `T`,
`rho`, `rho_l0`, `rho_v0` positive and `rho_v0 < rho_l0`. If `T >= t_crit`: `state` (single phase). Else
`saturation_t`; if `rho >= rho_l` or `rho <= rho_v`: `state` (single phase). Else Derivation: the molar
volume of the mixture is `1 / rho = (1 - x) / rho_l + x / rho_v`; solving for `x` gives
`x = (1 / rho - 1 / rho_l) / (1 / rho_v - 1 / rho_l)`; then `flash_tq` gives the mixture.
