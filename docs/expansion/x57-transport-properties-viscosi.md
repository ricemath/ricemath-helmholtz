# X57: transport properties and melting/sublimation lines

## Ordinary water (Rust, HELM-WATER-TRANSPORT-RS)

Implemented from the supplied IAPWS R12-08 and R15-11 releases, with permission and hashes
in `PROVENANCE.md`. Attribution: International Association for the Properties of Water and Steam.
All functions are generic for f32 and f64, allocation-free and usable without std:

```rust
pub fn water_viscosity<T: Float>(t: T, rho: T) -> Result<T, Error>
pub fn water_viscosity_enhanced<T: Float>(t: T, rho: T, drho_dp: T, drho_dp_ref: T) -> Result<T, Error>
pub fn water_conductivity<T: Float>(t: T, rho: T) -> Result<T, Error>
pub fn water_conductivity_enhanced<T: Float>(t: T, rho: T, critical: &WaterConductivityCritical<T>) -> Result<T, Error>
```

`WaterConductivityCritical<T>` has public fields `cp`, `cv`, `viscosity`, `drho_dp`,
`drho_dp_ref`. Temperature is K, density kg/m³, derivatives kg/(m³ Pa), heat capacities
J/(kg K), viscosity Pa s and conductivity W/(m K). Reference derivatives are at 970.644 K
at the input density. cp >= cv > 0, viscosity > 0, derivatives >= 0; all finite.
The base calls omit enhancement. Enhanced calls use the scientific correlations throughout,
including clipping negative susceptibility differences and the conductivity small-y cutoff.
Critical trigonometric expressions use libm at f64 precision, then convert to the caller type.

Validation: generated 80-digit mpmath O values and float64 math X values, independent of
Rust code, with Rust replay in both precisions. Generators verify viscosity table 4,
conductivity table 4, and viscosity table 5 enhancement factors using its rounded correlation
lengths. Full EOS-dependent table 5 state values cannot be reproduced from these releases
alone: neither supplies all EOS derivatives and heat capacities. Enhancement replay therefore
also uses explicitly synthetic caller inputs, without claiming these are water EOS states.

Left out: water EOS coefficients and automatic EOS evaluation (caller input by design),
industrial conductivity's approximate reference derivative (scientific derivative supplied
by caller), transport for other fluids. Melting and sublimation are now implemented by the separate
`water_melting` Rust module (IAPWS R14-08(2011)).
Pressure-dependent physical validity and phase stability remain caller checks.

## Language coverage

C and Java expose both precisions of all seven water calls: `water_viscosity`,
`water_viscosity_enhanced`, `water_conductivity`, `water_conductivity_enhanced`,
`melting_pressure`, `melting_range`, and `sublimation_pressure`.
MATLAB/Octave wrappers are generated from the C header for both precisions.
The Excel XLL exposes all seven in worksheet double precision.
Reference replay, invalid inputs and measured documentation examples cover these interfaces.

Continuation: Python ctypes and pyo3, Perl, native Go, WebAssembly/JavaScript,
and the Office.js Excel add-in still need these calls, reference replays, invalid-input
checks, function lists and measured examples. No unsupported-language exception was added
for them. Ada is mentioned as a native port in the packet prose but has no authorized
`ada/` path or named implementation step in this packet.
