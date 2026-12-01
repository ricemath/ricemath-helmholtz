# ricemath-helmholtz

A generic multiparameter Helmholtz equation-of-state engine for pure fluids in Rust, for `f32` and `f64`. A
fluid is caller data: the reducing values and the coefficients of the ideal-gas part (logarithm, power and
Planck-Einstein terms) and of the residual part (polynomial, exponential, Gaussian bell-shaped and non-analytic
terms) of the reduced Helmholtz energy `a / (R T) = alpha0(delta, tau) + alphar(delta, tau)`. The engine gives
the derivatives of both parts, the state from `(T, rho)` (pressure, energies, entropy, heat capacities, speed of
sound, fugacity coefficient), the density from `(p, T)`, the saturation state at a given temperature or pressure,
ancillary equations, virial coefficients and the `(p, T)` flash. `no_std`, no allocation (borrowed coefficient
slices), no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

The crate ships no fluid coefficients: no water, CO2 or refrigerant data. Fluid files come later, each after its
source and licence are read and recorded in `PROVENANCE.md`.

Units: molar SI. `T` in K, `rho` in mol/m^3, `p` in Pa, energies in J/mol, entropy and heat capacities in
J/(mol K), the speed of sound in m/s.

## Status: release 0.1 ready for the owner

All release 0.1 rows are complete. The owner publishes the first release. Nothing is on crates.io yet;
the crate keeps `publish = false`. The `(p, h)` and `(p, s)` flashes are not in release 0.1.
See the [release checklist](docs/release-checklist-0.1.md) for the owner steps.

Every function is checked against an mpmath oracle at 60 digits (an independent `mpmath.diff` computation at 110
digits must agree), against numpy and scipy textbook forms in float64, and by properties (limits, differences,
monotonic runs).

```rust
use ricemath_helmholtz::{PowerTerm, Residual, residual::alphar};

// a made-up residual part (no real fluid)
let power = [
    PowerTerm { n: -1.0_f64, d: 1, t: 1.5, l: 0, gamma: 0.0 },
    PowerTerm { n: 0.2, d: 3, t: 0.0, l: 1, gamma: 1.0 },
];
let res = Residual { power: &power, gauss: &[], nonanalytic: &[] };
let r = alphar(&res, 0.5, 1.2).unwrap();
let z = 1.0 + 0.5 * r.a_d; // the compressibility factor
assert!(z > 0.0 && z < 1.0);
```

## Functions

The 16 public numerical functions below are available at the crate root and through their modules.
Methods and ranges summarize the [specs](spec/); term and input checks remain as specified there.
Worst route O errors are measured in units of `eps * scale`, not relative error or ULPs, from
[the validation report](docs/validation-report.json). `eps` is the precision's machine epsilon;
`scale` includes term magnitudes or propagated solver noise (see [PLAN.md](PLAN.md)).
The measurements use made-up test fluids and do not establish accuracy for a real fluid.

| Function | Module | Method (from spec formula) | Stated range (from spec range_note) | f64 worst | f32 worst |
|---|---|---|---|---:|---:|
| `alpha0` | `ideal` | Logarithm, power and stable Planck-Einstein terms | delta, tau > 0; fixtures delta 1e-6–2.5, tau 0.05–20 | 1.636e+00 | 1.078e+00 |
| `power_terms` | `residual` | Sum n delta^d tau^t, optionally times exp(-gamma delta^l) | delta >= 0, tau > 0; fixtures delta 0–3.5, tau 0.3–3 | 1.898e+00 | 1.464e+00 |
| `gauss_terms` | `residual` | Sum n delta^d tau^t exp(-eta (delta-epsilon)^2 - beta (tau-gamma)^2) | delta >= 0, tau > 0; term rules in fluid | 4.924e+00 | 1.127e+01 |
| `nonanalytic_terms` | `residual` | Sum n Delta^b delta psi; expanded derivatives at delta = 0 | delta >= 0, tau > 0; Delta = 0 gives NoValue | 3.178e+01 | 2.514e+01 |
| `alphar` | `residual` | Sum power, Gaussian and non-analytic terms | delta >= 0, tau > 0; non-analytic Delta = 0 gives NoValue | 2.138e+00 | 1.309e+00 |
| `state` | `state` | Helmholtz derivatives: p = rho R T (1 + delta alphar_d); h = R T (1 + tau (alpha0_t + alphar_t) + delta alphar_d) | T, rho > 0; fixtures T/Tc 0.5–3, rho/rho_c 1e-4–2.5; unstable states give NoValue | 2.233e+01 | 3.144e+01 |
| `density_pt` | `density` | Newton on pressure from vapor and liquid starts; stable root by Gibbs energy | p, T > 0; root in (0, rho_max]; fixtures T/Tc 0.7–2 | 4.389e-01 | 3.864e-01 |
| `saturation_t` | `saturation` | Newton on (delta_l, delta_v) for equal pressure and Gibbs energy using J and K | 0 < T < Tc; 0 < rho_v0 < rho_l0; fixtures T/Tc 0.5–0.995 | 2.749e-01 | 3.192e-01 |
| `saturation_p` | `saturation_p` | Newton on (T, rho_l, rho_v), Cramer's rule and step halving | 0 < p < pc, 0 < T0 < Tc, 0 < rho_v0 < rho_l0; fixtures T/Tc 0.5–0.97 | 1.788e-01 | 1.507e-01 |
| `ancillary_pressure` | `ancillary` | ln(p/pc) = (Tc/T) sum n theta^t | term exponent > 0; 0 < T <= Tc; fixtures T/Tc 0.1–1 | 6.702e-01 | 6.916e-01 |
| `ancillary_liquid_density` | `ancillary` | rho_l/rho_c = 1 + sum n theta^t | term exponent > 0; 0 < T <= Tc; fixtures T/Tc 0.1–1 | 6.853e-01 | 6.205e-01 |
| `ancillary_vapor_density` | `ancillary` | ln(rho_v/rho_c) = sum n theta^t | term exponent > 0; 0 < T <= Tc; fixtures T/Tc 0.1–1 | 8.200e-01 | 4.960e-01 |
| `virial_b` | `virial` | B = alphar_d(0, tau) / rho_red | T > 0; fixtures 100–4000 K | 3.368e-01 | 5.028e-01 |
| `virial_c` | `virial` | C = alphar_dd(0, tau) / rho_red^2 | T > 0; fixtures 100–4000 K | 7.024e-01 | 9.414e-01 |
| `boyle_temperature` | `virial` | Bisection on B(T) = 0 | 0 < T_lo < T_hi; B changes sign, else NoValue | 0.000e+00 | 4.032e-01 |
| `flash_pt` | `flash` | Stable density_pt, then state; phase from critical values | p, T > 0; fixtures T/Tc 0.7, 0.9 and supercritical | 2.411e+00 | 1.827e+00 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
