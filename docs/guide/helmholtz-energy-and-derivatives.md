# Evaluate Helmholtz energy and its derivatives

Use `alpha0` (ideal-gas part) and `alphar` (residual part) to evaluate the dimensionless reduced Helmholtz free energy `a / (R T)` and its
first and second partial derivatives in reduced density `delta = rho / rho_red` and inverse reduced temperature `tau = t_red / T`.
The terms are logarithm, power and Planck-Einstein (ideal), and power, exponential, Gaussian bell-shaped and non-analytic (residual).

## Run the calculation

```rust
use ricemath_helmholtz::{Error, Ideal, PlanckEinstein, PowerTerm, Residual, alpha0, alphar};
// Made-up coefficients, not a real fluid. All values are dimensionless.
let planck = [PlanckEinstein { v: 1.0_f64, theta: 2.0 }];
let ideal = Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &planck };
let power = [PowerTerm { n: -1.0, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
let residual = Residual { power: &power, gauss: &[], nonanalytic: &[] };
let (delta, tau) = (0.5, 1.2);
let i = alpha0(&ideal, delta, tau)?;
let r = alphar(&residual, delta, tau)?;
println!("alpha = {}, Z = {}", i.a + r.a, 1.0 + delta * r.a_d);
println!("d alphar / d tau = {}", r.a_t);
assert!((r.a_d + tau).abs() < 1e-12);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `ideal`, `residual` | none | finite; `theta > 0`; `1 <= d <= 64`, `l <= 64`; `gamma > 0` if `l > 0` | `InvalidInput` names the field |
| `delta` | none | `alpha0`: > 0; `alphar`: >= 0; finite | `InvalidInput` (`delta`) |
| `tau` | none | finite, > 0 | `InvalidInput` (`tau`) |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient. Gaussian and non-analytic field rules are in [fluid.rs](../../src/fluid.rs).
- `Error::NoValue`: a derivative is not finite, or a non-analytic term has `Delta = 0` (`delta = tau = 1`).

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `alpha0` | 1.636 / 16 | 1.078 / 16 |
| `alphar` | 2.138 / 16 | 1.309 / 16 |
| `power_terms` | 1.898 / 16 | 1.464 / 16 |
| `gauss_terms` | 4.924 / 32 | 1.127e1 / 64 |
| `nonanalytic_terms` | 3.178e1 / 128 | 2.514e1 / 256 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- The derivatives are plain partials, not multiplied by `delta` or `tau`.
- Pass `tau`, not temperature.
- Prefer `f64` for far Gaussian or non-analytic tails: some `f32` reference rows underflow and were dropped.
- `delta = 0` is valid only for the residual part.

## Related

- [`alpha0`](../../src/ideal.rs) and [`alphar`](../../src/residual.rs), with the [ideal](../../spec/ideal.yaml) and [residual](../../spec/residual.yaml) specs
- [State from temperature and density](state-from-temperature-and-density.md)
- [Virial coefficients and Boyle temperature](virial-coefficients-and-boyle-temperature.md)
