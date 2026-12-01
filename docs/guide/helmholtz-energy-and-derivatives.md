# Evaluate Helmholtz energy and its derivatives

Use `alpha0` and `alphar` to compute dimensionless ideal-gas and residual Helmholtz energy and their first and second partial derivatives in reduced density delta and inverse temperature tau. The ideal part includes Planck-Einstein terms (Span); residual forms include Span-Wagner power and Gaussian terms and the Wagner-Pruss IAPWS-95 non-analytic form. These names describe implemented forms; the cited publications were not read and no real-fluid coefficients are supplied.

## Run the calculation
```rust
use ricemath_helmholtz::{Error, Ideal, PlanckEinstein, PowerTerm, Residual, alpha0, alphar};
// Made-up coefficients, not a real fluid. All reduced inputs are dimensionless.
let planck = [PlanckEinstein { v: 1.0_f64, theta: 2.0 }];
let ideal = Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &planck };
let power = [PowerTerm { n: -1.0, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
let residual = Residual { power: &power, gauss: &[], nonanalytic: &[] };
let delta = 100.0 / 1000.0; // rho / rho_red, both in mol/m^3
let tau = 300.0 / 350.0; // t_red / T, both in K
let total = alpha0(&ideal, delta, tau)?.plus(alphar(&residual, delta, tau)?);
let molar_energy = 8.314 * 350.0 * total.a; // R T alpha, J/mol
assert!(molar_energy.is_finite() && total.a_dd.is_finite());
assert_eq!(alphar(&residual, 0.0, tau)?.a, 0.0); // zero-density limit
assert!(matches!(alpha0(&ideal, 0.0, tau), Err(Error::InvalidInput { .. })));
Ok::<(), Error>(())
```
## Inputs, units and ranges
| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `delta = rho / rho_red` | none | finite; > 0 for `alpha0`, >= 0 for residual functions | `InvalidInput` (`delta`) |
| `tau = t_red / T` | none | finite, > 0 | `InvalidInput` (`tau`) |
| `ideal`, `residual`, or term slices | none | coefficient rules in [Fluid types](../../src/fluid.rs); Planck-Einstein `theta > 0` | `InvalidInput` names the coefficient |

`Derivs` fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt` are plain partial derivatives with respect to delta and tau. They are dimensionless, without extra factors of delta or tau.
## Handle the errors
- `Error::InvalidInput { name, reason }`: correct the named reduced input or coefficient.
- `Error::NoValue`: a value or derivative is not finite, or a non-analytic term has Delta = 0 at delta = tau = 1. Avoid that singular point.
## Check the accuracy
| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `alpha0` | 1.636 / 16 | 1.078 / 16 |
| `alphar` | 2.138 / 16 | 1.309 / 16 |
| `power_terms` | 1.898 / 16 | 1.464 / 16 |
| `gauss_terms` | 4.924 / 32 | 1.127e1 / 64 |
| `nonanalytic_terms` | 3.178e1 / 128 | 2.514e1 / 256 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error. The measurements use made-up coefficients and establish no real-fluid accuracy. The [ideal spec](../../spec/ideal.yaml) and [residual spec](../../spec/residual.yaml) give reference domains and citation limitations.
## Avoid these pitfalls
- Pass inverse reduced temperature, not T in K. Reduced energy `a` is not J/mol; multiply by R T for molar Helmholtz energy.
- `power_terms`, `gauss_terms` and `nonanalytic_terms` evaluate separate residual slices. `alphar` sums `(power + gauss) + nonanalytic` in that order.
- Residual functions accept delta = 0 exactly. The ideal logarithm does not.
- `alpha0` uses stable `exp_m1` and `ln_1p` forms for Planck-Einstein terms. Do not replace them with a direct `exp(theta * tau)` expression.
- For pressure, entropy and heat capacities in SI units, use `state` instead of combining derivatives yourself.
## Related
- [`alpha0`](../../src/ideal.rs) and its [spec](../../spec/ideal.yaml)
- [Residual functions](../../src/residual.rs) and their [spec](../../spec/residual.yaml)
- [State from temperature and density](state-from-temperature-and-density.md)
- [Virial coefficients and Boyle temperature](virial-coefficients-and-boyle-temperature.md)
- [Guide index](index.md)
