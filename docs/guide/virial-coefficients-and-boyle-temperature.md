# Compute virial coefficients and Boyle temperature

Use `virial_b` and `virial_c` to compute the second virial coefficient B (m³/mol) and third virial coefficient C (m⁶/mol²), and `boyle_temperature` to find the temperature (K) where B = 0. The density virial expansion is `Z = 1 + B rho + C rho² + ...`; B and C come from zero-density residual Helmholtz derivatives. Boyle temperature uses bisection.

## Run the calculation
```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual,
    boyle_temperature, virial_b, virial_c};
// Made-up coefficients, not a real fluid. B changes sign at t_red.
let term = |n, d, t| PowerTerm { n, d, t, l: 0, gamma: 0.0 };
let power = [term(1.0_f64, 1, 0.0), term(-1.0, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
let fluid = Fluid {
    t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.03,
    t_crit: 300.0, p_crit: 831_400.0, rho_crit: 1000.0, rho_max: 4000.0,
    ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
    residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
};
let b = virial_b(&fluid, 600.0)?;
let c = virial_c(&fluid, 600.0)?;
let boyle = boyle_temperature(&fluid, 150.0, 600.0)?;
assert!(b > 0.0 && c > 0.0);
assert!(virial_b(&fluid, boyle)?.abs() < 1e-12);
assert!(matches!(boyle_temperature(&fluid, 400.0, 600.0), Err(Error::NoValue { .. })));
assert!(matches!(virial_b(&fluid, 0.0), Err(Error::InvalidInput { .. })));
Ok::<(), Error>(())
```
## Inputs, units and ranges
| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `fluid` | molar SI | finite positive constants; `rho_max > rho_crit`; valid terms | `InvalidInput` names the field |
| `t` | K | finite, > 0 | `InvalidInput` (`t`) |
| `t_lo`, `t_hi` | K | finite, `0 < t_lo < t_hi`; B changes sign or an endpoint is zero | `InvalidInput` for the interval; `NoValue` for no sign change |
## Handle the errors
- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient. An extreme temperature can give an invalid reduced `tau`.
- `Error::NoValue`: B has no sign change across the bracket, or a residual evaluation or result is not finite. Choose a valid bracket or check the model.
## Check the accuracy
| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `virial_b` | 3.368e-1 / 16 | 5.028e-1 / 16 |
| `virial_c` | 7.024e-1 / 16 | 9.414e-1 / 16 |
| `boyle_temperature` | 0 / 16 | 4.032e-1 / 16 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error. The measurements use made-up coefficients and establish no real-fluid accuracy. Reference temperatures span 100 K to 4000 K; this is not a fluid validity range.
## Avoid these pitfalls
- These are density virial coefficients, not coefficients of a pressure expansion. Use molar density in mol/m³.
- `B = alphar_delta(0, tau) / rho_red`; `C = alphar_delta_delta(0, tau) / rho_red²`.
- A zero B removes only the first density correction. It does not make a finite-density gas ideal.
- No sign change does not prove that the model has no Boyle temperature outside the supplied interval.
## Related
- [Virial functions](../../src/virial.rs) and their [spec](../../spec/virial.yaml)
- [Helmholtz energy and derivatives](helmholtz-energy-and-derivatives.md)
- [State from temperature and density](state-from-temperature-and-density.md)
- [Guide index](index.md)
