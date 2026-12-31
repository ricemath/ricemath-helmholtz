# Worked examples

These examples use made-up coefficients, not real-fluid data.

## Find pressure in a tank

At 300 K, the tank holds 1 mol/m³ of a synthetic ideal gas. The gas constant is 8.314 J/(mol K).

```rust
use ricemath_helmholtz::{Fluid, Ideal, Residual, state};

let fluid = Fluid {
    t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.028,
    t_crit: 300.0, p_crit: 1.0e6, rho_crit: 1000.0, rho_max: 5000.0,
    ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
    residual: Residual { power: &[], gauss: &[], nonanalytic: &[] },
};
let point = state(&fluid, 300.0, 1.0).unwrap();
println!("{:.3} Pa", point.p);
```

```python
from pyrmathhelmholtz import Fluid, Ideal, Residual, state

fluid = Fluid(t_red=300.0, rho_red=1000.0, r=8.314, molar_mass=0.028,
              t_crit=300.0, p_crit=1e6, rho_crit=1000.0, rho_max=5000.0,
              ideal=Ideal(a1=0.0, a2=0.0, c=2.5, power=[], planck=[]),
              residual=Residual(power=[], gauss=[], nonanalytic=[]))
point = state(fluid, 300.0, 1.0)
print(f"{point.p:.3f} Pa")
```

```text
2494.200 Pa
```

This is the pressure estimate for the specified amount of gas in the tank.

## Estimate boiling pressure

A one-term ancillary fit uses a critical temperature of 300 K and critical pressure of 831400 Pa. Estimate pressure at 270 K.

```rust
use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure};

let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
let p = ancillary_pressure(&terms, 300.0, 831400.0, 270.0).unwrap();
println!("{:.3} Pa", p);
```

```python
from pyrmathhelmholtz import AncillaryTerm, ancillary_pressure

terms = [AncillaryTerm(n=-4.0, t=1.5)]
p = ancillary_pressure(terms, 300.0, 831400.0, 270.0)
print(f"{p:.3f} Pa")
```

```text
222421.531 Pa
```

Use this fit as a quick pressure estimate or as a starting value for a saturation calculation.

## Find the Boyle temperature

A synthetic residual model has a reference temperature of 100 K. Find where its first virial correction reaches zero between 100 K and 300 K.

```rust
use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual, boyle_temperature};

let power = [
    PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
    PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
];
let fluid = Fluid {
    t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
    t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
    ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
    residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
};
let t = boyle_temperature(&fluid, 100.0, 300.0).unwrap();
println!("{:.3} K", t);
```

```python
from pyrmathhelmholtz import Fluid, Ideal, PowerTerm, Residual, boyle_temperature

power = [PowerTerm(n=-1.0, d=1, t=1.0, l=0, gamma=0.0),
         PowerTerm(n=0.5, d=1, t=0.0, l=0, gamma=0.0)]
fluid = Fluid(t_red=100.0, rho_red=8.0, r=1.0, molar_mass=0.125,
              t_crit=100.0, p_crit=1.0, rho_crit=4.0, rho_max=20.0,
              ideal=Ideal(a1=0.0, a2=0.0, c=1.5, power=[], planck=[]),
              residual=Residual(power=power, gauss=[], nonanalytic=[]))
t = boyle_temperature(fluid, 100.0, 300.0)
print(f"{t:.3f} K")
```

```text
200.000 K
```

At this temperature, the model's first low-density correction to ideal-gas behavior is zero.
