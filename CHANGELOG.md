# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, and the caller data types of a fluid
  (`Fluid`, `Ideal`, `Residual` and the term types) with their input checks; `Derivs`, `Phase`,
  `AncillaryTerm`.
- `ideal`: `alpha0`, the ideal-gas part and its derivatives with the stable Planck-Einstein forms.
- `residual`: `power_terms`, `gauss_terms`, `nonanalytic_terms`, `alphar`, valid at `delta = 0`.
- Unit tests and the replay of every fixture row of the seed functions (f64 and f32).
- Stub modules and specs for the other 11 functions; fixtures for all of them from an mpmath oracle, a
  second mpmath route (`mpmath.diff`) and numpy/scipy values; fixture and spec checks in the gate.
- No fluid coefficients: fluids are caller data; the test sets are made up.
