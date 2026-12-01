# Compute virial coefficients and Boyle temperature

Use `virial_b` and `virial_c` to compute the second virial coefficient B (m³/mol) and third virial coefficient C (m⁶/mol²) at temperature T (K),
and `boyle_temperature` to find the Boyle temperature (K), where B(T) = 0. B and C come from the zero-density limit of the residual
Helmholtz energy, as in `Z = 1 + B rho + C rho^2`; the Boyle temperature is found by bisection.

## Run the calculation

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual, boyle_temperature, virial_b, virial_c};
// Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
let power = [
    PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
    PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
    PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
];
let fluid = Fluid {
    t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.03,
    t_crit: 300.0, p_crit: 831_400.0, rho_crit: 1000.0, rho_max: 4000.0,
    ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
    residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
};
let b = virial_b(&fluid, 300.0)?;
let c = virial_c(&fluid, 300.0)?;
let boyle = boyle_temperature(&fluid, 400.0, 900.0)?;
println!("B = {b} m^3/mol, C = {c} m^6/mol^2, Boyle T = {boyle} K");
assert!((b + 0.0005).abs() < 1e-12 && (boyle - 600.0).abs() < 1e-6);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| a field of `fluid` | K, mol/m³, Pa, SI | finite, positive constants; `rho_max > rho_crit`; valid terms | `InvalidInput` names the field |
| `t` | K | finite, > 0 | `InvalidInput` (`t`) |
| `t_lo` | K | finite, > 0 | `InvalidInput` (`t_lo`) |
| `t_hi` | K | finite, > `t_lo`; B changes sign or is 0 at an end | `InvalidInput` (`t_hi`); no sign change: `NoValue` |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient.
- `Error::NoValue`: a result is not finite, or B has the same sign at both ends. Widen or split the interval.

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `virial_b` | 3.368e-1 / 16 | 5.028e-1 / 16 |
| `virial_c` | 7.024e-1 / 16 | 9.414e-1 / 16 |
| `boyle_temperature` | 0 / 16 | 4.032e-1 / 16 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- Results are molar SI: not cm³/mol and not m³/kg.
- With two roots inside the interval, the end signs can agree and the call fails.
- The series is for low density; at finite density use `state`.
- Limits in °C give wrong results. Reference rows cover 100 K to 4000 K; the Boyle search has only 6 rows.

## Related

- [`virial_b`](../../src/virial.rs) and its [spec](../../spec/virial.yaml)
- [State from temperature and density](state-from-temperature-and-density.md)
- [Helmholtz energy and derivatives](helmholtz-energy-and-derivatives.md)
