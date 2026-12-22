# PLAN: ricemath-helmholtz

Status: all rows of release 0.1 are done. The owner publishes the first release. Nothing is published;
the crate keeps `publish = false`.

Plan row: THERMO-3 (`ricemathplan/domains/thermo-thermo-chem.md`): "Generic multiparameter Helmholtz EOS
engine (pure fluids): state from (T,rho), flash (p,T), (p,h), (p,s), saturation, ancillaries; fluid files from
published papers", source "CoolProp (MIT) structure and fluid JSON (MIT; verify data provenance), Span & Wagner
papers", size XL, risk note "Thermo property data provenance; Helmholtz flash robustness near critical points".
THERMO-2 (`ricemath-steam`, IF97) defers IAPWS-95 to this engine; THERMO-4 (cubic EOS) and THERMO-5 (property
data) are other crates.

## Overlap and risk check (why the crate is still worth it)

1. CoolProp (C++, MIT) is the reference engine; Rust has only C++ bindings (`coolprop-sys`), so no `no_std`,
   no WebAssembly without a C++ build, and no `f32`.
2. This crate is pure Rust, `no_std`, allocates nothing (borrowed coefficient slices), runs in `f32` and `f64`,
   and gives the same bits on every platform (`libm`).
3. Data provenance (the plan risk): release 0.1 ships NO fluid coefficients. Fluids are caller data. A fluid
   file comes later, one at a time, only from a source whose licence is read and recorded in `PROVENANCE.md`.
4. Flash robustness near the critical point (the plan risk): the solvers have written methods, stop rules and
   typed `NoConvergence`; fixtures go to T/Tc = 0.995 with propagated-noise bounds, and say where they stop.
5. Every function has fixtures from a 60-digit mpmath oracle, an independent `mpmath.diff` route at 110
   digits, a float mirror that sets each tolerance, and provenance written down.

## Scope of release 0.1

Molar SI units: `T` in K, `rho` in mol/m^3, `p` in Pa, energies in J/mol, `s`, `cv`, `cp` in J/(mol K), `w`
in m/s (the molar mass in kg/mol). `delta = rho / rho_red`, `tau = t_red / T`.

| Module | Functions and types | Row |
|---|---|---|
| `fluid` | `Fluid`, `Ideal`, `IdealPower`, `PlanckEinstein`, `Residual`, `PowerTerm`, `GaussTerm`, `NonAnalyticTerm`, `AncillaryTerm`, `Phase`, `Derivs`; the `check` methods | seed |
| `ideal` | `alpha0` | seed |
| `residual` | `power_terms`, `gauss_terms`, `nonanalytic_terms`, `alphar` | seed |
| `state` | `State`, `state` | STATE-PROPERTIES-FROM-T-RHO |
| `density` | `density_pt` | DENSITY-FROM-P-T |
| `saturation` | `Saturation`, `saturation_t` | SATURATION-AT-T |
| `saturation_p` | `SaturationP`, `saturation_p` | SATURATION-AT-P |
| `ancillary` | `ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density` | ANCILLARY-EQUATIONS |
| `virial` | `virial_b`, `virial_c`, `boyle_temperature` | VIRIAL-COEFFICIENTS |
| `flash` | `FlashPhase`, `PtFlash`, `flash_pt` | PT-FLASH |

## Scope cuts (decisions the owner can change)

1. No fluid coefficient file (no water, CO2, refrigerants). The CoolProp fluid JSON was not read and its data
   licence was not checked (no network in the seed); IAPWS-95 and Span-Wagner papers were not read. A row that
   adds a fluid needs the source read and its licence row in `PROVENANCE.md` first (owner decision).
2. The (p, h) and (p, s) flashes are later (they need a two-phase quality and a 2-D solve). The (p, T) flash
   gives the stable single-phase root; on the saturation line it gives the vapor root (no two-phase state).
3. Saturation needs caller start densities (from the ancillary equations or a previous state). No automatic
   start and no critical-point solver in the crate in 0.1.
4. Term kinds: polynomial, exponential (`exp(-gamma delta^l)`), Gaussian bell-shaped and the non-analytic
   form of the critical region. Not in 0.1: the GERG-2008 and Lemmon double-exponential terms, the
   generalized Planck-Einstein forms with `cosh`/`sinh`, mixtures and departure functions.
5. Ordinary-water viscosity and conductivity are implemented in `water_viscosity` and
   `water_conductivity` (IAPWS releases; mass SI units, caller EOS inputs). Transport for other fluids,
   melting and sublimation lines remain later; surface tension is in `ancillary`.
6. Validity ranges of an equation of state are the caller's business: the crate checks only the mathematical
   domain (`delta >= 0`, `tau > 0`, positive constants) and `rho <= rho_max` in the solvers.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`. All transcendental math goes
  through `libm` (`sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `pow`); `powi` is a fixed product loop. Constants are
  `T::from_f64` of a decimal literal.
- G2. `no_std` without the default feature `std`. No allocation: the coefficients are borrowed slices in
  `Fluid`, `Ideal`, `Residual`. `#![forbid(unsafe_code)]`. Only dependency: `libm`.
- G3. Errors: one `#[non_exhaustive]` enum. `InvalidInput { name, reason }` names the first bad argument in
  the order of the signature, or the field of the fluid or term (`t_red`, `n`, `d`, `beta`, ...);
  `NoValue` when a result is not finite, a state is mechanically unstable, a root does not exist, or
  `Delta = 0` in a non-analytic term; `NoConvergence` when a solver does not meet its stop rule or goes to
  the trivial solution.
- G4. Input rules (in `src/fluid.rs` and each module doc): fluid constants finite and `> 0`,
  `rho_max > rho_crit`; ideal terms finite, `theta > 0`; power and Gaussian terms `1 <= d <= 64`, `l <= 64`,
  `gamma > 0` when `l >= 1`, `eta, beta >= 0`; non-analytic `a >= 1`, `b > 0`, `0 < beta <= 1/2`,
  `A, B, C, D > 0` (these keep every power of `(delta - 1)^2` non-negative, so the forms are finite at
  `delta = 1`); `delta >= 0` (the derivative functions), `tau > 0`, `T, rho, p > 0` (the state and solvers).
- G5. `Derivs` holds the plain partial derivatives `a, a_d, a_t, a_dd, a_dt, a_tt`. The residual functions
  accept `delta = 0` exactly and give the limits there (expanded forms with no division by `delta`), so the
  virial coefficients are `alphar_d(0) / rho_red` and `alphar_dd(0) / rho_red^2`.
- G6. Stable forms: the Planck-Einstein terms use `q = exp(-x)` and `m = exp_m1(-x)` (`ln(-m)` for
  `x <= ln 2`, else `ln_1p(-q)`), finite and accurate from `x = 1e-12` to `x = 2000`; `ln_phi` uses
  `ln_1p(delta alphar_d)`; `theta = (t_crit - T) / t_crit` in the ancillaries.
- G7. Solvers: Newton with written stop rules (`|step| <= 4 eps`, or the noise floor `<= 1024 eps` with no
  further decrease), step limits, and typed failure. Density: Newton from the ideal-gas density (vapor branch)
  and from `rho_max` (liquid branch). Saturation at T: the Newton form of Akasaka (2008) on
  `(delta_l, delta_v)` with `J = delta (1 + delta alphar_d)` and `K = delta alphar_d + alphar + ln delta`.
  Saturation at p: Newton on `(T, rho_l, rho_v)` with Cramer's rule and step halving.
- G8. The sum order is fixed: `alphar = (power + gauss) + nonanalytic`, each kind in slice order.

## Sources and validation routes

- Route O: mpmath at 60 digits of the method formulas (`tools/oracle/formulas.py`), rounded to f64; for the
  solvers, `mpmath.findroot` of the defining equations (equal pressure and Gibbs energy; the mechanically
  stable roots of `p(rho) = p` found by a scan of the whole `(0, rho_max]`).
- Route S: independent, at 110 digits: `mpmath.diff` of the value-only functions `alpha0(delta, tau)`,
  `alphar(delta, tau)` (straight from the term definitions, no derivative formula shared with route O) and of
  the dimensional Helmholtz energy `a(T, rho)` for the state; for the solvers the residual of the defining
  equations with route S pressures and Gibbs energies; the critical point from `dp/drho = d2p/drho2 = 0`.
  The generator stops when O and S differ by more than `1e-30` of the row scale.
- Route X: numpy float64 textbook forms (the forms that divide by `delta`) and scipy `brentq`/`fsolve`
  (`tools/oracle/routex.py`). No independent Helmholtz package is installed (CoolProp and `thermo` are not in
  the oracle environment), so route X is a coarse check of the same mathematics. A value farther than `1e-9`
  of the scale from O is dropped.
- Route P: the `mono` column (ancillary values, the saturation pressure and densities, `B(T)`) and the
  property tests of each test file (named in each spec).
- The bound of each row: `|y - o| <= k eps scale`. `scale` is `|o|` plus the magnitude of the terms of the
  formula (sums of terms, property formulas), or plus the propagated evaluation noise (solvers: the pressure
  noise divided by `dp/drho`; for saturation the noise of `J` and `K` through the inverse Jacobian). `k` is,
  per function and output code, the smallest power of two at least 4 times the largest error of a float
  mirror of the stated method (`tools/oracle/mirror.py`), and at least 16. f32 rows whose scale is below
  1e-30 (underflow), whose mirror gives no value, or whose bound exceeds 1 % of `|o|` are not written (counts
  in the header).

## Test fluids (made-up, caller data)

`tests/fixtures/cases.tsv` holds three ideal sets, three power sets, two Gaussian sets, two non-analytic sets,
three ancillary sets and two fluids built from them. Every coefficient is made up for the tests; none belongs
to a real fluid. Fluid 1 (polynomial and exponential terms) and fluid 2 (plus Gaussian and non-analytic terms)
have a vapor-liquid region; their critical points are computed by the generator (route O, checked by route S)
and stored rounded to f32.

## Hard cases (rows in the fixtures; `tests/fixtures.rs` checks that they exist)

| Case | What the test compares |
|---|---|
| Planck-Einstein `theta tau` from 0.0125 to 800 | relative to the term magnitudes; `q`, `m` forms (plain `exp(x)` overflows, `1 - exp(-x)` cancels) |
| `delta = 0` for every term kind and for `alphar` | the limits (the plain forms divide by `delta`: route X has no value there) |
| Non-analytic terms within 1e-7 of `delta = 1` and 1e-4 of `tau = 1`; `Delta = 0` exactly | the values (k 128 in f64); `NoValue` at `delta = tau = 1` |
| Gaussian and non-analytic terms far from their centre (values near 1e-220) | f64 rows; f32 rows below 1e-30 are dropped (underflow) |
| Dilute gas (`rho/rho_c = 1e-4`): `ln_phi` | `ln_1p` form |
| Liquid states (pressure a small difference of large terms) | scale with the term magnitudes |
| Unstable states (`dp/drho <= 0`) | `NoValue` rows |
| Saturation at T/Tc 0.995 | propagated-noise scale (the bound grows near the critical point) |
| Density with no root (`p = 1e12`) | `NoValue` |

## Accuracy table

Largest route O errors from `docs/validation-report.json`, in units of `eps * scale` as defined above.
These are measurements on made-up coefficient sets, not real-fluid accuracy claims. The report's `k`
is the largest fixture tolerance factor for each function and precision; each row uses its own bound.

| Function | f64 worst | f32 worst | k (f64) | k (f32) |
|---|---:|---:|---:|---:|
| `alpha0` | 1.636e+00 | 1.078e+00 | 1.600e+01 | 1.600e+01 |
| `power_terms` | 1.898e+00 | 1.464e+00 | 1.600e+01 | 1.600e+01 |
| `gauss_terms` | 4.924e+00 | 1.127e+01 | 3.200e+01 | 6.400e+01 |
| `nonanalytic_terms` | 3.178e+01 | 2.514e+01 | 1.280e+02 | 2.560e+02 |
| `alphar` | 2.138e+00 | 1.309e+00 | 1.600e+01 | 1.600e+01 |
| `state` | 2.233e+01 | 3.144e+01 | 1.280e+02 | 2.560e+02 |
| `density_pt` | 4.389e-01 | 3.864e-01 | 1.600e+01 | 1.600e+01 |
| `saturation_t` | 2.749e-01 | 3.192e-01 | 1.600e+01 | 1.600e+01 |
| `saturation_p` | 1.788e-01 | 1.507e-01 | 1.600e+01 | 1.600e+01 |
| `ancillary_pressure` | 6.702e-01 | 6.916e-01 | 1.600e+01 | 1.600e+01 |
| `ancillary_liquid_density` | 6.853e-01 | 6.205e-01 | 1.600e+01 | 1.600e+01 |
| `ancillary_vapor_density` | 8.200e-01 | 4.960e-01 | 1.600e+01 | 1.600e+01 |
| `virial_b` | 3.368e-01 | 5.028e-01 | 1.600e+01 | 1.600e+01 |
| `virial_c` | 7.024e-01 | 9.414e-01 | 1.600e+01 | 1.600e+01 |
| `boyle_temperature` | 0.000e+00 | 4.032e-01 | 1.600e+01 | 1.600e+01 |
| `flash_pt` | 2.411e+00 | 1.827e+00 | 1.600e+01 | 1.600e+01 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (arguments), the largest measured error in units of the fixture
bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `HELM-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, ideal and residual parts, oracle, fixtures, stubs, specs, gate | - |
| STATE-PROPERTIES-FROM-T-RHO | `state`: `State`, `state` | - |
| DENSITY-FROM-P-T | `density`: `density_pt` | - |
| SATURATION-AT-T | `saturation`: `Saturation`, `saturation_t` | - |
| SATURATION-AT-P | `saturation_p`: `SaturationP`, `saturation_p` | - |
| ANCILLARY-EQUATIONS | `ancillary`: three functions | - |
| VIRIAL-COEFFICIENTS | `virial`: three functions | - |
| PT-FLASH | `flash`: `FlashPhase`, `PtFlash`, `flash_pt` | state and density rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 16 functions in f64 and f32, fluid and term structs, error details, generated header, C test, no_std static library, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/`, private JavaScript wrapper and declarations, fixture replay with native bits, docs/wasm.md and gate-checked Node example | C library rows |
| PYTHON-1 to -4 | Python package `python/ricemath_helmholtz/` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md and pytest-checked example | C library rows |

Each function row edits only its own module file and spec file and makes its own test file, so the six rows
without a dependency run in parallel on disjoint files. Only the seed and the report row edit `src/lib.rs` and
`tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md`, `CHANGELOG.md` and
`PLAN.md`.

## Later, not in 0.1

Fluid coefficient files (each after its source and licence are read: IAPWS-95, CO2, refrigerants); the (p, h)
and (p, s) flashes and two-phase states; automatic saturation starts and a critical-point solver; GERG-style
and generalized Planck-Einstein terms; mixtures; transport properties for other fluids; the Python package,
WebAssembly and calculator pages; units.

## Not measured or not done in the seed

- No book or paper was read: every citation is `read: none` with locator `missing`. The term forms, the
  non-analytic derivative formulas and the Akasaka method are as the seed author recalls them; route S
  (`mpmath.diff` of the definitions) checks the derivative formulas, not the recall of the published forms.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them (`tests/replay_guard.rs`). The mirror uses numpy `power`, `exp`, `expm1`,
  `log`, `log1p`, `sqrt`; the crate uses `libm`; the factor 4 covers the difference (the seed functions meet
  every f64 and f32 row with it).
- The solver fixtures start close to the solution (5 % of the density gap; `t0` 0.2 % above); global
  convergence from far starts is not tested.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
