# Estimate vapor pressure and saturated densities with ancillary equations

Use `ancillary_pressure`, `ancillary_liquid_density` and `ancillary_vapor_density` to estimate vapor pressure (Pa) and saturated liquid and
vapor densities (mol/m³) at temperature T (K). These ancillary equations are fitted correlations in `theta = 1 - T / Tc`, with your coefficients.
They are fits, not the equation of state; their usual use is to start a saturation solver.

## Run the calculation

```rust
use ricemath_helmholtz::{
    AncillaryTerm, Error, ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density,
};
// Made-up fit coefficients, not a real fluid. Tc = 300 K, pc = 831400 Pa, rhoc = 1000 mol/m^3.
let p_terms = [AncillaryTerm { n: -4.0_f64, t: 1.0 }];
let l_terms = [AncillaryTerm { n: 2.0_f64, t: 0.5 }];
let v_terms = [AncillaryTerm { n: -3.0_f64, t: 0.5 }];
let p = ancillary_pressure(&p_terms, 300.0, 831_400.0, 270.0)?;
let rho_l = ancillary_liquid_density(&l_terms, 300.0, 1000.0, 270.0)?;
let rho_v = ancillary_vapor_density(&v_terms, 300.0, 1000.0, 270.0)?;
println!("p = {p} Pa, liquid {rho_l}, vapor {rho_v} mol/m^3");
assert!(p < 831_400.0 && rho_l > 1000.0 && rho_v < 1000.0);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `terms`: `n`, `t` | none | `n` finite; exponent `t` finite, > 0 | `InvalidInput` (`n`, `t`) |
| `t_crit` | K | finite, > 0 | `InvalidInput` (`t_crit`) |
| `p_crit` or `rho_crit` | Pa or mol/m³ | finite, > 0 | `InvalidInput` (that name) |
| `t` | K | `0 < t <= t_crit` | `InvalidInput` (`t`) |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient.
- `Error::NoValue`: the result is not finite in the number type. Check the coefficients.

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `ancillary_pressure` | 6.702e-1 / 16 | 6.916e-1 / 16 |
| `ancillary_liquid_density` | 6.853e-1 / 16 | 6.205e-1 / 16 |
| `ancillary_vapor_density` | 8.200e-1 / 16 | 4.960e-1 / 16 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- The forms differ: `ln(p/pc) = (Tc/T) sum n theta^t`; `rhoL/rhoc = 1 + sum n theta^t`; `ln(rhoV/rhoc) = sum n theta^t`.
- A term's `t` is an exponent, not a temperature.
- The table above measures the arithmetic, not how well a fit matches any fluid.
- Reference rows cover T from 0.1 Tc to Tc. `f32` or `f64` must be the same for all inputs.

## Related

- [`ancillary_pressure`](../../src/ancillary.rs) and its [spec](../../spec/ancillary.yaml)
- [Saturation from temperature or pressure](saturation-from-temperature-or-pressure.md)
- [Density and flash from pressure and temperature](density-and-flash-from-pressure-and-temperature.md)
