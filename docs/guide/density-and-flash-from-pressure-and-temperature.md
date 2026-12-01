# Compute density and flash from pressure and temperature

Use `density_pt` to solve the molar density (mol/m³) from pressure p (Pa) and temperature T (K), the inverse of the equation of state p(T, rho).
Use `flash_pt`, a pure-fluid PT flash, to get the stable density, the phase (liquid, vapor or supercritical) and all state properties.
Both use Newton iteration; the stable root has the least Gibbs energy.

## Run the calculation

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual, Phase, density_pt, flash_pt};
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
let rho = density_pt(&fluid, 100_000.0, 350.0, Phase::Vapor)?;
let flash = flash_pt(&fluid, 100_000.0, 350.0)?;
println!("rho = {rho} mol/m^3, phase = {:?}", flash.phase);
println!("h = {} J/mol", flash.state.h);
assert!((flash.state.p - 100_000.0).abs() < 1e-6 && rho > 0.0);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| a field of `fluid` | K, mol/m³, Pa, SI | finite, positive constants; `rho_max > rho_crit`; valid terms | `InvalidInput` names the field |
| `p` | Pa | finite, > 0, with a root in `(0, rho_max]` | `InvalidInput` (`p`); no root: `NoValue` |
| `t` | K | finite, > 0 | `InvalidInput` (`t`) |
| `phase` | none | `Liquid`, `Vapor`, `Stable` (`density_pt` only) | fixed by the type |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient.
- `Error::NoValue`: neither branch gives a root within 200 steps. Check `p`, `rho_max` and the model.
- `flash_pt` also passes on the `NoValue` cases of `state`.

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `density_pt` | 4.389e-1 / 16 | 3.864e-1 / 16 |
| `flash_pt` | 2.411 / 16 | 1.827 / 16 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- `Phase::Vapor` or `Phase::Liquid` falls back to the other branch when the asked one has no root.
- On the saturation line the result is the vapor root; no two-phase state or quality is formed.
- `Supercritical` means `t > t_crit` and `p > p_crit`; else `rho > rho_crit` is `Liquid`.
- Use Pa, not bar or MPa. The density is molar, not mass.

## Related

- [`density_pt`](../../src/density.rs) and its [spec](../../spec/density.yaml)
- [`flash_pt`](../../src/flash.rs) and its [spec](../../spec/flash.yaml)
- [State from temperature and density](state-from-temperature-and-density.md)
- [Saturation from temperature or pressure](saturation-from-temperature-or-pressure.md)
