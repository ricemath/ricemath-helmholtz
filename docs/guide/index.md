# Choose a pure-fluid Helmholtz equation-of-state calculation

Find a Rust function for pure-fluid pressure (Pa), molar density (mol/m³), energy (J/mol), saturation or Helmholtz derivatives from the quantities you know. All guides use caller-supplied coefficients; the crate ships no real-fluid data.

## What you can compute

The task groups follow the [README](../../README.md). Each page includes a runnable example, input units and domains, errors and validation bounds.

- [Compute pressure, energy and heat capacities from temperature and density](state-from-temperature-and-density.md): Evaluate a thermodynamic state, including sound speed and fugacity.
- [Compute density and flash from pressure and temperature](density-and-flash-from-pressure-and-temperature.md): Solve for density or select the stable single-phase PT flash state.
- [Compute vapor-liquid saturation at temperature or pressure](saturation-from-temperature-or-pressure.md): Solve coexistence equations for vapor pressure, boiling point and saturated densities using caller start values.
- [Estimate vapor pressure and saturated densities with ancillary equations](vapor-pressure-and-saturated-densities.md): Evaluate fitted correlations or obtain starting densities for a saturation solve.
- [Compute virial coefficients and Boyle temperature](virial-coefficients-and-boyle-temperature.md): Evaluate dilute-gas density corrections and find a zero of the second virial coefficient.
- [Evaluate Helmholtz energy and its derivatives](helmholtz-energy-and-derivatives.md): Evaluate ideal Planck-Einstein and residual power, Gaussian and non-analytic contributions.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Get a standard deviation with the result; the plain call does not change.

## Which function do I need?

| Question or search term | Function | Guide |
|---|---|---|
| I know temperature and density; need pressure, enthalpy, entropy, internal energy or heat capacity cv/cp. | `state` | [State from T and rho](state-from-temperature-and-density.md) |
| How do I get sound speed, compressibility factor Z or log fugacity coefficient? | `state` | [State properties](state-from-temperature-and-density.md) |
| I know pressure and temperature; need molar density or a liquid/vapor branch. | `density_pt` | [Density from p and T](density-and-flash-from-pressure-and-temperature.md) |
| Which phase is stable? Need a PT flash and full state. | `flash_pt` | [Stable PT flash](density-and-flash-from-pressure-and-temperature.md) |
| What is the saturation pressure or vapor pressure at a temperature? | `saturation_t` | [Saturation at T, Akasaka iteration](saturation-from-temperature-or-pressure.md) |
| What is the boiling point or saturation temperature at a pressure? | `saturation_p` | [Saturation at p](saturation-from-temperature-or-pressure.md) |
| I have an ancillary fit; need vapor pressure or saturated liquid/vapor densities, or solver starts. | `ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density` | [Ancillary correlations](vapor-pressure-and-saturated-densities.md) |
| Need second/third virial coefficients B/C or the dilute-gas expansion of Z. | `virial_b`, `virial_c` | [Virial coefficients](virial-coefficients-and-boyle-temperature.md) |
| At what temperature does B vanish? Need Boyle temperature. | `boyle_temperature` | [Boyle temperature](virial-coefficients-and-boyle-temperature.md) |
| Need reduced Helmholtz energy, alpha0/alphar or plain partial derivatives. | `alpha0`, `alphar` | [Helmholtz derivatives](helmholtz-energy-and-derivatives.md) |
| Need Planck-Einstein, Span-Wagner power/Gaussian or Wagner-Pruss IAPWS-95 non-analytic terms separately. | `alpha0`, `power_terms`, `gauss_terms`, `nonanalytic_terms` | [Term contributions](helmholtz-energy-and-derivatives.md) |

For mass density, convert to molar density by dividing by molar mass (kg/mol). Use kelvin for temperature and pascals for pressure. Mathematical input checks do not certify a real-fluid model's validity range; see [PLAN.md](../../PLAN.md).
