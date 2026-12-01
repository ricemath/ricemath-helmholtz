# Compute vapor-liquid saturation at temperature or pressure

Use `saturation_t` to compute saturation (vapor) pressure (Pa) and saturated liquid and vapor densities (mol/m³) at temperature T (K).
Use `saturation_p` to compute the saturation temperature (boiling point, K) and both densities at pressure p (Pa).
This is the pure-fluid vapor-liquid equilibrium (VLE) of a Helmholtz equation of state: `saturation_t` uses the Newton form of Akasaka (2008).

## Run the calculation

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual, saturation_p, saturation_t};
// Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
let power = [
    PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
    PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
];
let fluid = Fluid {
    t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.03,
    t_crit: 300.0, p_crit: 831_400.0, rho_crit: 1000.0, rho_max: 4000.0,
    ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
    residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
};
let at_t = saturation_t(&fluid, 270.0, 1900.0, 300.0)?;
println!("p = {} Pa, liquid {}, vapor {} mol/m^3", at_t.p, at_t.rho_l, at_t.rho_v);
let at_p = saturation_p(&fluid, 249_420.0, 240.0, 2500.0, 150.0)?;
println!("T = {} K after {} steps", at_p.t, at_p.iterations);
assert!(at_t.rho_l > at_t.rho_v && at_p.t < fluid.t_crit);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| a field of `fluid` | K, mol/m³, Pa, SI | finite, positive constants; `rho_max > rho_crit`; valid terms | `InvalidInput` names the field |
| `t` (`saturation_t`) | K | `0 < t < t_crit` | `InvalidInput` (`t`) |
| `p` (`saturation_p`) | Pa | `0 < p < p_crit` | `InvalidInput` (`p`) |
| `t0` (start) | K | `0 < t0 < t_crit` | `InvalidInput` (`t0`) |
| `rho_l0`, `rho_v0` (starts) | mol/m³ | `0 < rho_v0 < rho_l0` | `InvalidInput` |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient.
- `Error::NoConvergence`: 100 steps without convergence; `saturation_t`: left its region or trivial solution; `saturation_p`: step halving exhausted. Give closer starts.
- `Error::NoValue`: a non-finite evaluation or output.

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `saturation_t` | 2.749e-1 / 16 | 3.192e-1 / 16 |
| `saturation_p` | 1.788e-1 / 16 | 1.507e-1 / 16 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- There is no automatic start. Take starts from a previous solution or from ancillary fits.
- Near the critical point the start must be close. Reference rows go to T/Tc = 0.995.
- Reference starts are close to the solution; convergence from far starts is not tested.
- The critical point itself is excluded; there is no critical-point solver.

## Related

- [`saturation_t`](../../src/saturation.rs) and its [spec](../../spec/saturation.yaml)
- [`saturation_p`](../../src/saturation_p.rs) and its [spec](../../spec/saturation_p.yaml)
- [Ancillary vapor pressure and saturated densities](vapor-pressure-and-saturated-densities.md)
- [Density and flash from pressure and temperature](density-and-flash-from-pressure-and-temperature.md)
