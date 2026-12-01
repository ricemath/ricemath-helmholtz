# Compute pressure, energy and heat capacities from temperature and density

Use `state` to compute pressure p (Pa), internal energy u, enthalpy h, Gibbs energy g (J/mol), entropy s, heat capacities cv and cp (J/(mol K)),
speed of sound w (m/s), compressibility factor Z and log fugacity coefficient from temperature T (K) and molar density (mol/m³).
It evaluates a pure-fluid multiparameter Helmholtz energy equation of state (EOS), with coefficients that you supply.

## Run the calculation

```rust
use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual, state};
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
let s = state(&fluid, 350.0, 100.0)?;
println!("p = {} Pa, Z = {}, h = {} J/mol", s.p, s.z, s.h);
println!("cv = {}, cp = {} J/(mol K), w = {} m/s", s.cv, s.cp, s.w);
assert!(s.p > 0.0 && s.cp > s.cv && s.w > 0.0);
Ok::<(), Error>(())
```

## Inputs, units and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| a field of `fluid` | K, mol/m³, Pa, SI | finite, positive constants; `rho_max > rho_crit`; valid terms | `InvalidInput` names the field |
| `t` | K | finite, > 0 | `InvalidInput` (`t`) |
| `rho` | mol/m³ | finite, > 0; mechanically stable | `InvalidInput` (`rho`); unstable: `NoValue` |

## Handle the errors

- `Error::InvalidInput { name, reason }`: correct the named argument or coefficient. An extreme `t` or `rho` can name `tau` or `delta`.
- `Error::NoValue`: `dp/drho <= 0`, `p <= 0`, `w^2 <= 0` or a non-finite value. Choose another state.

## Check the accuracy

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `state` | 2.233e1 / 128 | 3.144e1 / 256 |

From the [validation report](../validation-report.json): the unit is `eps * scale`, as [PLAN.md](../../PLAN.md) defines it, not a relative error.
The measurements use made-up coefficients and establish no real-fluid accuracy.

## Avoid these pitfalls

- Convert °C to K. Convert mass density (kg/m³) to molar density: divide by `molar_mass` (kg/mol).
- A two-phase `(t, rho)` is not detected: a metastable point still gives values.
- `delta = 1` with `tau = 1` exactly has no value when the model has a non-analytic term.
- The reference rows cover T/Tc 0.5 to 3 and rho/rho_c 1e-4 to 2.5.

## Related

- [`state`](../../src/state.rs) and its [spec](../../spec/state.yaml)
- [Density and flash from pressure and temperature](density-and-flash-from-pressure-and-temperature.md)
- [Saturation from temperature or pressure](saturation-from-temperature-or-pressure.md)
- [Helmholtz energy and derivatives](helmholtz-energy-and-derivatives.md)
