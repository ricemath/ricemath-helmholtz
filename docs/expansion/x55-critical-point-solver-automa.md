# X55: critical-point solver and automatic saturation starts (Rust crate)

`PLAN.md` left both out of release 0.1. The owner request of 2026-12-15 asked for them. They are in the
Rust crate only; the C, Python, wasm and other language layers do not have them yet.

## Built

In `ricemath_helmholtz::density`:

```rust
pub struct CriticalPoint<T> { pub t: T, pub rho: T, pub p: T, pub iterations: u32 }
pub fn critical_point<T: Float>(fluid: &Fluid<'_, T>, t0: T, rho0: T) -> Result<CriticalPoint<T>, Error>
```

In `ricemath_helmholtz::saturation`:

```rust
pub fn saturation_t_from_ancillary<T: Float>(fluid: &Fluid<'_, T>, liquid: &[AncillaryTerm<T>], vapor: &[AncillaryTerm<T>], t: T) -> Result<Saturation<T>, Error>
pub fn saturation_t_from_spinodal<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<Saturation<T>, Error>
```

Units are molar SI. References: `tests/data/critical_point.tsv`, made by
`python3 tools/oracle/gen_critical_point.py --date <date>` (mpmath 1.3.0, scipy).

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
