# Changelog

## Unreleased

- Python package `python/ricemath_helmholtz/` (ctypes over the C library, f64 and f32, not published), thread test, and a pytest-checked example in `docs/python.md`.
- WebAssembly module and private JavaScript wrapper in `wasm/`, f64 and f32, with build instructions and a gate-checked Node example in `docs/wasm.md` (not published).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_helmholtz.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

- Shared API: sealed `Float` trait (`f32`, `f64`, `libm`), typed `Error`, caller fluid and term types,
  input checks, `Derivs`, `Phase`, `State`, `Saturation`, `SaturationP`, `PtFlash` and `FlashPhase`.
- `ideal`: `alpha0`, with stable Planck-Einstein evaluation and first and second derivatives.
- `residual`: `power_terms`, `gauss_terms`, `nonanalytic_terms`, `alphar`, including delta = 0 limits.
- `state`: `state`, properties from temperature and molar density.
- `density`: `density_pt`, vapor, liquid and stable roots from pressure and temperature.
- `saturation`: `saturation_t`; `saturation_p`: `saturation_p`, with caller start densities.
- `ancillary`: `ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density`.
- `virial`: `virial_b`, `virial_c`, `boyle_temperature`.
- `flash`: `flash_pt`, stable density, phase label and state from pressure and temperature.
- Numerical functions and result types re-exported at the crate root.
- [Validation report](docs/validation-report.json) records route O worst errors and route X row counts
  for all 16 functions in both precisions; the gate checks its reproducibility. Rust tests replay the
  generated fixtures and check properties, including in host `no_std` mode.
- Pure Rust, no allocation, no unsafe code, `no_std` without the default `std` feature; only `libm`.
- No fluid coefficients: fluids are caller data; the test coefficient sets are made up.
- Release metadata and [owner checklist](docs/release-checklist-0.1.md); publishing remains disabled.
