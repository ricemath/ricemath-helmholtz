# Release notes

- Add ordinary-water transport and phase-boundary APIs for C, Java, MATLAB/Octave, and the Excel XLL.

## Unreleased

<!-- parts -->
- GitHub check: the gate runs with corrected tool versions.

- Pages: Kotlin, PHP, Swift and Visual Basic have a page (package in preparation), a link in the Languages line and a gate step.

- R package: link the static C library, so the installed package loads after the build folder is removed; the README example test runs all examples in one environment.
- C library: the shared library names itself (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program that links with it finds it where it is installed, not in the build folder. The release archives are checked for this name, and the library is run from a folder with no build folder.

- README: Rust examples show all code users need to copy and run.

- Wheels: each wheel job of `.github/workflows/wheels.yml` stages LICENSE-MIT, LICENSE-APACHE and NOTICE before `maturin build` (`tools/python/stage_licences.sh`) and checks its wheels before the upload (`tools/python/check_wheel_licences.py`); `tests/wheel_licence_staging.rs` refuses a step that does not. The gate uses the same two scripts.
- Licence: NOTICE holds the licence texts of the crates that compiled packages contain (`tools/third_party_notices.py`, a gate step with `--check`). The wheel carries NOTICE with its licence files; libm is MIT only in NOTICE. The npm package and the C archive carry NOTICE (checked by `--check-packages`).
- Docs: the install lines of the public pages name no version number; a test (`tests/install_lines_no_version.rs`) in the gate refuses one on a pip or npm install line.
- Tests: the gate (`tools/gate.sh`) and each platform job of `release-ci.yml` run `cargo test` in the unpacked crate package, as a user gets it; tests of the repository itself (documents, lint, generators, other languages) are not in the package and still run in `tools/gate.sh`.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the developer's computer before merge, so they no longer start a GitHub run.
- Excel: add the seven ordinary-water functions of the C library: `MELTING_PRESSURE`, `MELTING_RANGE`, `SUBLIMATION_PRESSURE`, `WATER_VISCOSITY`, `WATER_VISCOSITY_ENHANCED`, `WATER_CONDUCTIVITY` and `WATER_CONDUCTIVITY_ENHANCED`.
- C#: every function with an uncertainty form in the C header (the ancillary functions, surface tension, the four water transport functions, sublimation and melting pressure) has an overload of the same name that takes `Measured(value, stdDev)` and returns a `MeasuredResult` (value, std_dev, gradient, warnings), and a `...Propagate` method with spans and a correlation matrix. `ErrorKind` has `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain calls do not change.
- R: replay tests, invalid-input tests and documented gate-checked examples for all 13 term, ancillary-saturation and mixture functions (`power_terms`, `gauss_terms`, `nonanalytic_terms`, `double_exp_terms`, `sinh_cosh_terms`, `ancillary_temperature`, `saturation_p_from_ancillary`, `saturation_t_from_ancillary`, `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure`, `mixture_alpha_departure`), plus input-coercion and row-count checks in `r/R/helmholtz.R` and `r/src/helmholtz.c`.
- Tests: `cargo test` passes on a computer with only Rust. A test that needs another program (`python3`, `bash`, `cc`, `cobc`, `gfortran`, `gprbuild`) prints `SKIP: <program> is not installed` and returns; with `RICEMATH_REPO_TESTS=1` (exported by `tools/gate.sh`) a missing program fails the test.
- Go: add `MeltingPressure`, `SublimationPressure`, `WaterViscosity`, `WaterViscosityEnhanced`, `WaterConductivity` and `WaterConductivityEnhanced` in native Go, each with `U` and `Propagate` forms. Every function with an uncertainty form in the C header now has one in Go; a gate test checks this.
- Go, JavaScript and R: the water viscosity, conductivity, melting pressure and sublimation pressure functions. Go has the six plain functions (`WaterViscosity`, `WaterViscosityEnhanced`, `WaterConductivity`, `WaterConductivityEnhanced`, `MeltingPressure`, `SublimationPressure`) and their `U` and `Propagate` forms. JavaScript and R take a measured `t` for six functions. Each folder has a test that compares the C header with its functions.
- COBOL: add the `_propagate` (uncertainty) calls of the six water functions (`water_viscosity`, `water_viscosity_enhanced`, `water_conductivity`, `water_conductivity_enhanced`, `sublimation_pressure`, `melting_pressure`), an example `cobol/examples/uncertain_water.cob`, and a test that fails when a C uncertainty function has no COBOL form.
- Packaging: the crates.io and source packages hold the `benches/` files named by `Cargo.toml`; `tools/check_package_files.py` (gate step) fails when a named bench, test or example is not packed.

- Ada: `Water_Melting.Melting_Pressure` and `Sublimation_Pressure` have a measured-temperature overload (value, standard deviation, gradient and note). A gate test (`tests/ada_uncertain_coverage.rs`) compares the C header with `ada/src/`. The four water transport functions still lack an Ada uncertainty form.
- Excel: the add-in and the XLL have new functions with `_U` at the end. They take the inputs, then one standard deviation for each input, and give a row: value, std_dev, note. The add-in has eight (the ancillary and surface tension functions); the XLL has these and six water functions. Existing formulas do not change.
- Python: build a source package (no built C library) and free-threaded 3.14t wheels in wheels.yml; the ctypes layer can load the C functions from the pyo3 module file.
- Python, R and Perl: the water viscosity and conductivity, melting and sublimation functions; R also `saturation_t_from_spinodal`, `vaporization`, `saturation_slopes`, the five flashes and `joule_thomson_inversion_zero_density`; Perl also `critical_point`, `saturation_t_from_ancillary` and `saturation_t_from_spinodal`. R and Perl pages name the functions they do not offer yet.
- JavaScript and TypeScript: the WebAssembly module and the package now have the seven ordinary-water functions of the C library: `waterViscosity`, `waterViscosityEnhanced`, `waterConductivity`, `waterConductivityEnhanced`, `meltingPressure`, `meltingRange` and `sublimationPressure` (function numbers 45 to 51). Six of them also take a measured `t` (see the next entry).

- Ada: add `Ancillary_Temperature` and `Saturation_P_From_Ancillary` (package `Saturation_P_Auto`).

- Ada: add `Water_Melting` with `Melting_Pressure`, `Melting_Range` and `Sublimation_Pressure`.

- Ada: add `Double_Exp_Terms`, `Spinodal_Densities` and the `Water_Transport` package (water viscosity and conductivity, plain and enhanced).

- Go: add `MeltingRange` and `IceForm` for the melting curve temperature range of ice.

- COBOL: a user page, a water example, and the COBOL tests (replay and water reference data) now run in the gate. The replay test is corrected (case offset, status kind, null-pointer call). The mixture, flash and other listed calls have no COBOL call yet; the page names them.
- COBOL: the mixture reducing values (`reducing_gerg`, `reducing_lj`) are tested from COBOL in the gate.
- Fortran: new calls for water viscosity, water conductivity, ice melting pressure and range, sublimation pressure, the mixture reducing values (GERG and Lemmon-Jacobsen) and the departure energy; a user page; the Fortran tests now run in the gate. Outputs now stay unchanged on an error, and empty term lists pass a valid pointer.
- C release: new archives for Windows on ARM64 and for the levels x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline.

- Ada: the tolerances and stop rules now use the machine epsilon of each type (`Real'Model_Epsilon`), as Rust does. Results can change a little: for `Float` the old value was 8 times too large and for `Long_Float` 4 times too large, so a few last digits of solver results may differ.
- C users can include the optional header `ricemath_helmholtz_uncertain.h` for `_propagate` calls (and `_propagate_f32`) of the twelve in-scope functions: value, standard deviation, optional correlation table, note and optional full gradient. The plain header does not change.

- Rust: ordinary-water viscosity and thermal conductivity (IAPWS), with optional critical enhancement from caller EOS inputs.

- Rust users can turn on the feature `simd`. On x86-64 processors with AVX2 the two batch functions then use AVX2, with the same bits as before.
- With the feature `simd` on ARM64 processors, the two batch functions use NEON, with the same bits as before.
- Rust users can call `ancillary_liquid_density_batch` and `surface_tension_batch` for many temperatures at once. Each result has the same bits as the scalar function.

## 0.1.2 — Rust and Python 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 — Rust 2026-12-08; Python 2026-12-11; JavaScript 2026-12-12

- Rust users can install `ricemath-helmholtz` 0.1.1 from crates.io.
- Python users can install `pyrmathhelmholtz` 0.1.1 from PyPI. It offers calculations with 32-bit and 64-bit numbers through the C library.
- JavaScript and TypeScript users can install `@ricemath/helmholtz` 0.1.1 from npm. The WebAssembly module supports Node and web browsers.
- C users can build static and shared libraries from a checkout. The C API offers both number sizes. See the [C build guide](docs/c-api.md).

## 0.1.0 — Rust 2026-12-08

- Calculate pressure, energy, entropy, heat capacities and sound speed from temperature and density.
- Find liquid or vapor density from pressure and temperature. Get the stable state and its phase with `flash_pt`.
- Find the pressure at which a liquid boils at a given temperature. Find the boiling temperature at a given pressure. Supply starting liquid and vapor densities for these calculations.
- Estimate boiling pressure and liquid and vapor densities from your own fitted data.
- Calculate low-density gas corrections and find the Boyle temperature, where the first correction is zero.
- Evaluate the ideal-gas and residual energy parts and their first and second rates of change. The ideal part describes a gas with no interactions between molecules. The residual part describes the effect of those interactions.
- Use `f32` or `f64` numbers in Rust. The library uses no memory allocation and can run without the Rust standard library.
- Supply your own fluid model. The package includes no data for real fluids.
