# Numbers with an uncertainty

Use this page when you measured an input and want the standard deviation of the result. You do not need it to use the library.

## What you get

In release 0.2.0, Rust uses the measured types shared by the ricemath libraries
through `ricemath-core` (dependency alias `num_core`). The existing
`uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` paths
re-export those types; `Fraction` is available at the crate root and in `uncertain`.
A shared `Measured` goes directly into any `_u` function.
`Measured::from_fraction` rounds a fraction once and sets `std_dev` to zero;
zero means no measurement uncertainty, not exact floating-point representation.

Rust API change for 0.2.0: `Measured::new` returns
`num_core::measured::UncertainError`. The `_u` and `_propagate` signatures keep
Helmholtz's `uncertain::UncertainError`; `?` converts the shared error with the
same input name, reason and text. `Propagated` and `Budget` remain library types.

A measured number is a value and a standard deviation, `std_dev`. The standard deviation is in the unit of the input. For a temperature it is a difference in kelvin. The result has its own `std_dev`. The value of the result has the same bits as the plain result.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its types, its errors and its speed. It has no new argument. You install nothing more. If you never use this page, nothing is different for you.

## Plain and uncertain call side by side

| Plain | Uncertain |
|---|---|
| `water_viscosity(400.0, 900.0)?` | `water_viscosity_u(t, rho)?` with `t = Measured::new(400.0, 0.5)?` and `rho = Measured::new(900.0, 2.0)?` |
| Result: a number in Pa s. | Result: `value`, `std_dev` and `warning`. |

```rust
use ricemath_helmholtz::uncertain::{Measured, UncertainError};
use ricemath_helmholtz::water_melting::{IceForm, melting_pressure, melting_pressure_u};
use ricemath_helmholtz::water_viscosity::{water_viscosity, water_viscosity_u};
// Plain call: a number.
let plain = water_viscosity(400.0_f64, 900.0)?;
// Uncertain call: one measured number (value, std_dev) for each input, in the same order.
let t = Measured::new(400.0_f64, 0.5)?;
let rho = Measured::new(900.0_f64, 2.0)?;
let r = water_viscosity_u(t, rho)?;
assert_eq!(r.value.to_bits(), plain.to_bits());
assert!(r.std_dev > 0.0 && r.warning.is_none());
// An exact input has std_dev 0, so the result has std_dev 0.
let exact = water_viscosity_u(Measured::exact(400.0_f64), Measured::exact(900.0))?;
assert_eq!(exact.std_dev, 0.0);
// Near a limit: 251.5 K plus or minus 2 std_dev leaves the range of ice Ih.
let edge = melting_pressure_u(IceForm::Ih, Measured::new(251.5_f64, 0.5)?)?;
assert_eq!(edge.value.to_bits(), melting_pressure(IceForm::Ih, 251.5_f64)?.to_bits());
assert_eq!(edge.warning.map(|w| w.to_string()).as_deref(), Some("near_limit: t"));
// A std_dev that is negative gives an error that names std_dev.
let bad = Measured::new(400.0_f64, -1.0).unwrap_err();
assert_eq!(bad.to_string(), "std_dev is negative, infinite or NaN");
Ok::<(), UncertainError>(())
```

In Python, R, Go, Java, C#, Ada, Fortran, COBOL, Excel and the other languages, the same change applies: one measured number for each input, in the order of the plain function. See the page of your language for the exact form. In JavaScript, Perl and MATLAB the inputs count as independent: you cannot give a correlation there.

In C# the uncertain method has the same name as the plain method and takes one `Measured(value, stdDev)` for each input; `Measured.Exact(x)` is an exact input. The result is a `MeasuredResult` with `Value`, `StdDev`, `Gradient` and `Warnings`, and the `Propagate` methods take a correlation matrix.

```csharp
var plain = Helmholtz.WaterViscosity(298.15, 998.0);
var result = Helmholtz.WaterViscosity(new Measured(298.15, 0.1), new Measured(998.0, 0.5));
// result.Value has the bits of plain; result.StdDev is the standard deviation.
```

## Warnings

A warning `near_limit` names the input. It means that the nominal value plus or minus 2 standard deviations leaves the range of the input. You get the full result and the warning. It is not a failure. A nominal value outside the range is an error, as in the plain call. In Rust, `Display` shows `1.2 +/- 0.1 (warning: near_limit: t)`; other languages show the same name `near_limit` and the input name.

Near a corner, where the formula changes but the value stays continuous, you get the result with the warning `near_limit`. The larger of the two possible `std_dev` is given.

## An output that is unavailable

Near a jump, where the value changes in a step, the `std_dev` cannot be given. That output is unavailable, with the reason. The other outputs are normal. A function with one output gives an error. Use an exact input (`std_dev` 0), move the nominal value away from the jump, or use the plain call and judge the size of the step yourself.

## Correlated inputs

By default the inputs are independent. The `_propagate` forms take a correlation matrix. The matrix is symmetric, has 1 on its diagonal and is positive semidefinite. `check_correlation` tests a matrix. The variance of the result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with g the partial derivatives, u the standard deviations and r the correlations.

## The method is first order

The `std_dev` comes from the slope at the nominal value. It is a good estimate when the function is close to a straight line over a few standard deviations. For a large `std_dev`, or near a limit, check with the plain call at both ends.

## Related

- [Functions](../pages/functions.md): the uncertain form of each function, its warnings and its jumps.
- [Which function do I need?](index.md)
