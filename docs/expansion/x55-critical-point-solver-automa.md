# X55: critical-point solver and automatic saturation starts (Rust crate)

`PLAN.md` left both out of release 0.1. The owner request of 2026-12-15 asked for them. They are in the
Rust crate, the C library (and so the generated MATLAB gateway) and the wasm module with its
JavaScript and TypeScript wrapper. The Go package has them too (see "Go"). The Python (ctypes) layer has them too (see "Python"). The MATLAB/Octave layer and the Excel layers (Office.js and XLL) have them too (see "MATLAB and Excel"). The Perl and Ada layers do not have them yet.

## Built

In `ricemath_helmholtz::critical`:

```rust
pub struct CriticalPoint<T> { pub t: T, pub rho: T, pub p: T, pub iterations: u32 }
pub fn critical_point<T: Float>(fluid: &Fluid<'_, T>, t0: T, rho0: T) -> Result<CriticalPoint<T>, Error>
```

In the same module:

```rust
pub fn saturation_t_from_ancillary<T: Float>(fluid: &Fluid<'_, T>, liquid: &[AncillaryTerm<T>], vapor: &[AncillaryTerm<T>], t: T) -> Result<Saturation<T>, Error>
pub fn saturation_t_from_spinodal<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<Saturation<T>, Error>
```

Units are molar SI. References: `tests/data/critical_point.tsv`, made by
`python3 tools/oracle/gen_critical_point.py --date <date>` (mpmath 1.3.0, scipy).

## C and JavaScript

- C: `rm_helmholtz_critical_point`, `rm_helmholtz_saturation_t_from_ancillary` and
  `rm_helmholtz_saturation_t_from_spinodal`, each with an `_f32` form (`capi/tests/critical.rs`).
- wasm: `criticalPoint`, `saturationTFromAncillary` and `saturationTFromSpinodal`
  (`wasm/tests/critical.rs`). They have no fixture rows, so the replays of the other languages do not
  call them.

## Python

- ctypes: `critical_point`, `saturation_t_from_ancillary` and `saturation_t_from_spinodal`, each with an
  `_f32` form (`python/tests/test_critical.py`). They have no fixture rows, so the replay does not call
  them. The pyo3 module does not have them yet; they are in the `PENDING` list of
  `python/pyo3/tests/parity.py` with the other functions that the ctypes layer serves alone.

## MATLAB and Excel

- MATLAB/Octave: `ricemath.helmholtz.critical_point`, `saturation_t_from_ancillary` and
  `saturation_t_from_spinodal`, each with an `_f32` form. They are generated from the C header with the other
  functions (`matlab/generated/`), so they agree with the Rust results through the C library.
- Office.js: `CRITICAL_POINT`, `SATURATION_T_FROM_ANCILLARY` and `SATURATION_T_FROM_SPINODAL`
  (`excel/src/functions.ts`; `excel/tests/critical.test.ts` compares bits with the wasm members).
- XLL: `HELMHOLTZ.CRITICAL_POINT`, `HELMHOLTZ.SATURATION_T_FROM_ANCILLARY` and
  `HELMHOLTZ.SATURATION_T_FROM_SPINODAL` (`excel-xll/src/udf_list.h`). They have no fixture rows, so the XLL
  replay does not call them; `excel-xll/tests/harness.c` checks registration and the shape errors.

## Go

`go/critical.go`: `NewCriticalPoint` (returns `CriticalPoint`), `SaturationTFromAncillary` and
`SaturationTFromSpinodal`, ported from the Rust code. `go/critical_test.go` replays
`tests/data/critical_point.tsv` with the bounds of `tests/critical_point.rs`.

## Already present

- Automatic start at given pressure: `saturation_p::saturation_p_from_ancillary` (and
  `saturation_p::ancillary_temperature`).
- Spinodal densities: `density::spinodal_densities`.

## Left out

- A start at given pressure without ancillary fits (spinodal method): it needs a third nested
  bisection on temperature and a caller lower temperature. `saturation_p_from_ancillary` covers the
  pressure case when fits exist.
- A critical-point search with no start: the caller gives `(t0, rho0)`, for example the reducing values.
  A model can have more than one solution.
- A special method for models with non-analytic terms: they are singular at `delta = 1` or `tau = 1`,
  so the iteration can fail there.
