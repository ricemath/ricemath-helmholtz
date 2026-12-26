# Methods of the state module

Source file: `src/state.rs`. Molar SI units: `t` in K, `rho` in mol/m^3, energies in J/mol, `s`, `cv`,
`cp` in J/(mol K), `w` in m/s. `R` = `fluid.r`, `M` = `fluid.molar_mass`.

## state

What it calculates: `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` at `(T, rho)`.
Steps that the code does: check the fluid, `T > 0`, `rho > 0`. `delta = rho / rho_red`, `tau = t_red / T`,
`i = alpha0`, `r = alphar`. `x1 = delta r.a_d`, `x2 = delta^2 r.a_dd`, `x3 = delta tau r.a_dt`,
`dpr = 1 + 2 x1 + x2`, `z = 1 + x1`; `dpr <= 0` or `z <= 0` is `NoValue`. `tat = tau (i.a_t + r.a_t)`,
`ctt = tau^2 (i.a_tt + r.a_tt)`, `y = 1 + x1 - x3`. `w2 = R T / M (dpr - y^2 / ctt)`, `w2 <= 0` is `NoValue`.
`ar = i.a + r.a`, `cv = -R ctt`, `p = rho R T z`, `u = R T tat`, `h = R T (z + tat)`, `s = R (tat - ar)`,
`a = R T ar`, `g = R T (ar + z)`, `cp = cv + R y^2 / dpr`, `w = sqrt(w2)`, `dp_drho = R T dpr`,
`dp_dt = rho R y`, `ln_phi = r.a + x1 - ln_1p(x1)`. A field that is not finite is `NoValue`.
Source: the relations of the properties to the reduced Helmholtz energy are named in spec/state.yaml with
Span (2000) as background. The book was not read and the derivation is not written here, so the function is
in `docs/missing-citations.txt`.

## state_derived

What it calculates: `kappa_t`, `alpha_p`, `mu_jt`, `kappa_s`, `gamma`, `kappa_isentropic` from `state`.
Steps: `state(fluid, t, rho)`; then the formulas below; `NoValue` when a field is not finite.
Derivation from the definitions, with `p_rho = dp_drho` and `p_T = dp_dt` of the state:
- `kappa_t = (1 / rho) (d rho / dp)_T = 1 / (rho p_rho)`.
- `alpha_p = -(1 / rho) (d rho / dT)_p`. Since `(d rho / dT)_p = -p_T / p_rho` (implicit function
  `p(T, rho) = const`), `alpha_p = p_T / (rho p_rho)`.
- `mu_jt = (dT/dp)_h = (T (dv/dT)_p - v) / cp` (the standard relation) with `v = 1 / rho` and
  `(dv/dT)_p = alpha_p v`: `mu_jt = (T alpha_p - 1) / (rho cp)`.
- `kappa_s = 1 / (rho_m w^2)` with the mass density `rho_m = rho M` (definition of the speed of sound,
  `w^2 = (dp/d rho_m)_s`).
- `gamma = cp / cv`.
- `kappa_isentropic = -(v / p) (dp/dv)_s = rho_m w^2 / p`.

## State accessors

`State::to_array` gives the 13 fields in the order `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi`.

## StateDerived accessors

`StateDerived::to_array` gives the six fields in the order
`kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic`. It copies the fields; no validation, no
arithmetic.
