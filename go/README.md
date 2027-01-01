# helmholtz, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/helmholtz.svg)](https://pkg.go.dev/ricemath.com/helmholtz)

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

The Go package is named `helmholtz`. It is plain Go: it uses only the standard library and needs no C compiler.
It has the same numerical functions as the Rust crate `ricemath-helmholtz`.

## Install

Add the module to your application:

```sh
go get ricemath.com/helmholtz@latest
```

See [INSTALL.md](INSTALL.md) for fixed versions, offline builds, and clone tests.

Import the package:


```go
import helmholtz "ricemath.com/helmholtz"
```

- **Go version:** 1.24 or newer.
- **Platforms:** the package builds for linux/arm64, linux/amd64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. It has no third-party module.
- **Float types:** the package works with `float32` and `float64` (the type set `Float`).

## Quick start

Program 1 gets a result. It finds a pressure from a fitted curve. The fit values are made up and describe no real fluid.

<!-- program: result -->

```go
package main

import (
	"fmt"

	helmholtz "ricemath.com/helmholtz"
)

func main() {
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2000000476837158, T: 2.5}, {N: -3.0, T: 5.0}}
	p, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("pressure = %.10g Pa\n", p)
}
```

```text
pressure = 1.033121248e-23 Pa
```

Program 2 shows an error. It gives a bad input (`delta` of zero) and tests the error with `errors.Is` and `errors.As`.

<!-- program: error -->

```go
package main

import (
	"errors"
	"fmt"

	helmholtz "ricemath.com/helmholtz"
)

func main() {
	ideal := helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2, Theta: 1.8}}}
	_, err := helmholtz.Alpha0(&ideal, 0.0, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, helmholtz.ErrInvalidInput))
	var input *helmholtz.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field = %s; reason = %s\n", input.Name, input.Reason)
	}
}
```

```text
invalid input: true
field = delta; reason = must be finite and greater than 0
```

### The example fluid

The function examples below use this made-up fluid. It describes no real substance. Each example calls `exampleFluid()` to get it. Copy the function into your own code to run the examples.

```go
func exampleFluid() helmholtz.Fluid[float64] {
	return helmholtz.Fluid[float64]{
		TRed:      400.0,
		RhoRed:    5000.0,
		R:         8.314462661743164,
		MolarMass: 0.05000000074505806,
		TCrit:     404.45330810546875,
		PCrit:     5036424.5,
		RhoCrit:   5178.60400390625,
		RhoMax:    30000.0,
		Ideal:     helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2000000476837158, Theta: 1.7999999523162842}, {V: 0.6000000238418579, Theta: 4.699999809265137}}},
		Residual:  helmholtz.Residual[float64]{Power: []helmholtz.PowerTerm[float64]{{N: 0.3499999940395355, D: 1, T: 0.25, L: 0, Gamma: 0.0}, {N: -1.7300000190734863, D: 1, T: 1.5, L: 0, Gamma: 0.0}, {N: 0.47999998927116394, D: 2, T: 1.0, L: 0, Gamma: 0.0}, {N: -0.09929999709129333, D: 3, T: 0.0, L: 0, Gamma: 0.0}, {N: 0.0010000000474974513, D: 8, T: 0.0, L: 0, Gamma: 0.0}, {N: -0.03999999910593033, D: 2, T: 2.0, L: 1, Gamma: 1.0}, {N: 0.014999999664723873, D: 3, T: 3.0, L: 2, Gamma: 1.0}, {N: -0.0020000000949949026, D: 1, T: 4.0, L: 3, Gamma: 1.2999999523162842}}},
	}
}
```

## Functions

The Go package has one function for each numerical function of the library, with Go names. Methods keep their shared names in the headings (for example `Derivs::zero`); the Call line gives the Go name. `T` is `float32` or `float64`. All quantities use molar SI units: K, Pa, mol/m^3, J/mol, J/(mol K), m/s and kg/mol.

| Function | Go signature |
|---|---|
| [`Ideal::check`](#idealcheck) | `func (i Ideal[T]) Check() error` |
| [`Residual::check`](#residualcheck) | `func (r Residual[T]) Check() error` |
| [`Fluid::check`](#fluidcheck) | `func (f Fluid[T]) Check() error` |
| [`Derivs::zero`](#derivszero) | `func DerivsZero[T Float]() Derivs[T]` |
| [`Derivs::plus`](#derivsplus) | `func (d Derivs[T]) Plus(v Derivs[T]) Derivs[T]` |
| [`Derivs::to_array`](#derivsto_array) | `func (d Derivs[T]) ToArray() [6]T` |
| [`Alpha0`](#alpha0) | `func Alpha0[T Float](ideal *Ideal[T], delta, tau T) (Derivs[T], error)` |
| [`Alphar`](#alphar) | `func Alphar[T Float](res *Residual[T], delta, tau T) (Derivs[T], error)` |
| [`PowerTerms`](#powerterms) | `func PowerTerms[T Float](terms []PowerTerm[T], delta, tau T) (Derivs[T], error)` |
| [`GaussTerms`](#gaussterms) | `func GaussTerms[T Float](terms []GaussTerm[T], delta, tau T) (Derivs[T], error)` |
| [`NonanalyticTerms`](#nonanalyticterms) | `func NonanalyticTerms[T Float](terms []NonAnalyticTerm[T], delta, tau T) (Derivs[T], error)` |
| [`DoubleExpTerms`](#doubleexpterms) | `func DoubleExpTerms[T Float](terms []DoubleExpTerm[T], delta, tau T) (Derivs[T], error)` |
| [`SinhCoshTerms`](#sinhcoshterms) | `func SinhCoshTerms[T Float](sinh, cosh []PlanckEinstein[T], tau T) (Derivs[T], error)` |
| [`NewState`](#newstate) | `func NewState[T Float](fluid *Fluid[T], t, rho T) (State[T], error)` |
| [`NewStateDerived`](#newstatederived) | `func NewStateDerived[T Float](fluid *Fluid[T], t, rho T) (StateDerived[T], error)` |
| [`State::to_array`](#stateto_array) | `func (s State[T]) ToArray() [13]T` |
| [`StateDerived::to_array`](#statederivedto_array) | `func (s StateDerived[T]) ToArray() [6]T` |
| [`DensityPt`](#densitypt) | `func DensityPt[T Float](fluid *Fluid[T], p, t T, phase Phase) (T, error)` |
| [`SpinodalDensities`](#spinodaldensities) | `func SpinodalDensities[T Float](fluid *Fluid[T], t T) ([2]T, error)` |
| [`FlashPt`](#flashpt) | `func FlashPt[T Float](fluid *Fluid[T], p, t T) (PtFlash[T], error)` |
| [`SaturationT`](#saturationt) | `func SaturationT[T Float](fluid *Fluid[T], t, rhoL0, vaporStart T) (Saturation[T], error)` |
| [`NewSaturationP`](#newsaturationp) | `func NewSaturationP[T Float](fluid *Fluid[T], p, t0, rhoL0, vaporStart T) (SaturationP[T], error)` |
| [`NewVaporization`](#newvaporization) | `func NewVaporization[T Float](fluid *Fluid[T], t, rhoL0, rhoV0 T) (Vaporization[T], error)` |
| [`NewSaturationSlopes`](#newsaturationslopes) | `func NewSaturationSlopes[T Float](fluid *Fluid[T], t, liquid0, vapor0 T) (SaturationSlopes[T], error)` |
| [`FlashPh`](#flashph) | `func FlashPh[T Float](fluid *Fluid[T], p, h, tLo, tHi T) (PxFlash[T], error)` |
| [`FlashPs`](#flashps) | `func FlashPs[T Float](fluid *Fluid[T], p, s, tLo, tHi T) (PxFlash[T], error)` |
| [`FlashTq`](#flashtq) | `func FlashTq[T Float](fluid *Fluid[T], t, quality, rhoL0, vaporStart T) (QualityFlash[T], error)` |
| [`FlashPq`](#flashpq) | `func FlashPq[T Float](fluid *Fluid[T], p, quality, t0, rhoL0, vaporStart T) (QualityFlash[T], error)` |
| [`FlashTrho`](#flashtrho) | `func FlashTrho[T Float](fluid *Fluid[T], t, rho, rhoL0, vaporStart T) (DensityFlash[T], error)` |
| [`AncillaryPressure`](#ancillarypressure) | `func AncillaryPressure[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error)` |
| [`AncillaryLiquidDensity`](#ancillaryliquiddensity) | `func AncillaryLiquidDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)` |
| [`AncillaryVaporDensity`](#ancillaryvapordensity) | `func AncillaryVaporDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)` |
| [`AncillaryPressureDt`](#ancillarypressuredt) | `func AncillaryPressureDt[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error)` |
| [`AncillaryLiquidDensityDt`](#ancillaryliquiddensitydt) | `func AncillaryLiquidDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)` |
| [`AncillaryVaporDensityDt`](#ancillaryvapordensitydt) | `func AncillaryVaporDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)` |
| [`SurfaceTension`](#surfacetension) | `func SurfaceTension[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error)` |
| [`SurfaceTensionDt`](#surfacetensiondt) | `func SurfaceTensionDt[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error)` |
| [`AncillaryTemperature`](#ancillarytemperature) | `func AncillaryTemperature[T Float](terms []AncillaryTerm[T], tCrit, pCrit, tMin, p T) (T, error)` |
| [`SaturationPFromAncillary`](#saturationpfromancillary) | `func SaturationPFromAncillary[T Float](fluid *Fluid[T], pressure, liquid, vapor []AncillaryTerm[T], tMin, p T) (SaturationP[T], error)` |
| [`VirialB`](#virialb) | `func VirialB[T Float](f *Fluid[T], t T) (T, error)` |
| [`VirialC`](#virialc) | `func VirialC[T Float](f *Fluid[T], t T) (T, error)` |
| [`VirialBDt`](#virialbdt) | `func VirialBDt[T Float](f *Fluid[T], t T) (T, error)` |
| [`JouleThomsonZeroDensity`](#joulethomsonzerodensity) | `func JouleThomsonZeroDensity[T Float](f *Fluid[T], t T) (T, error)` |
| [`BoyleTemperature`](#boyletemperature) | `func BoyleTemperature[T Float](f *Fluid[T], lo, hi T) (T, error)` |
| [`JouleThomsonInversionZeroDensity`](#joulethomsoninversionzerodensity) | `func JouleThomsonInversionZeroDensity[T Float](f *Fluid[T], lo, hi T) (T, error)` |

Not in this language: Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure

The batch functions are in the Rust library only.

The `Float` type set of Go takes the place of these number operations.

The package also exports these types and values:

| Go type or value | Meaning |
|---|---|
| `Float` | Floating-point type constraint |
| `Fluid` | Caller constants, ideal and residual terms |
| `Ideal` | Ideal Helmholtz coefficients |
| `IdealPower` | Ideal power term |
| `PlanckEinstein` | Planck-Einstein or sinh/cosh term |
| `Residual` | Power, Gaussian and non-analytic term slices |
| `PowerTerm` | Polynomial or damped power term |
| `GaussTerm` | Gaussian term |
| `NonAnalyticTerm` | Non-analytic term |
| `DoubleExpTerm` | Double exponential term |
| `AncillaryTerm` | Ancillary power term |
| `Derivs` | Plain partial derivatives, without delta/tau multipliers |
| `State` | Thirteen state properties |
| `StateDerived` | Six response properties |
| `Saturation` | Pressure, two densities, iteration count |
| `SaturationP` | Temperature, two densities, iteration count |
| `Vaporization` | Saturation and latent heat, entropy, pressure slope |
| `SaturationSlopes` | Vaporization and coexistence slopes |
| `Phase` | Density root selection |
| `PhaseLiquid` | Largest mechanically stable root |
| `PhaseVapor` | Smallest mechanically stable root |
| `PhaseStable` | Least Gibbs energy; vapor on a tie |
| `FlashPhase` | Stable flash phase label |
| `FlashPhaseLiquid` | Liquid |
| `FlashPhaseVapor` | Vapor |
| `FlashPhaseSupercritical` | Above critical T and p |
| `PtFlash` | Density, phase and State |
| `PxFlash` | T, density and `Quality *T`; nil means single phase |
| `QualityFlash` | Coexistence properties and bulk density |
| `DensityFlash`, `DensityFlashKind` | Tagged result |
| `DensityFlashSingle`, `NewDensityFlashSingle` | State field |
| `DensityFlashTwoPhase`, `NewDensityFlashTwoPhase` | Quality and Flash fields |
| `error` | Standard Go error interface |
| `InvalidInputError`, `ErrInvalidInput` | Invalid argument or coefficient |
| `NoValueError`, `ErrNoValue` | No admissible result |
| `NoConvergenceError`, `ErrNoConvergence` | Iteration failure |

`Version` is the version shared with the Rust crate.

### Ideal::check

**In plain words:** Checks whether your ideal-gas model has valid numbers. Use this before you use a new set of coefficients.

**Call:** `func (i Ideal[T]) Check() error`

**Inputs:** none.

**Result:** `OK(())` if every field passes.

**Errors:** A field breaks the ideal rules; returns `InvalidInput` with its name. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Checks constants, then power terms, then Planck-Einstein terms in list order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
fluid := exampleFluid()
fmt.Println(fluid.Ideal.Check())
```

```text
<nil>
```

### Residual::check

**In plain words:** Checks whether your model for molecular interactions has valid numbers. Use this to catch bad coefficients before a calculation.

**Call:** `func (r Residual[T]) Check() error`

**Inputs:** none.

**Result:** `OK(())` if every field passes.

**Errors:** A field breaks the residual rules; returns `InvalidInput` with its name. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Checks power, Gaussian and non-analytic terms in that order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
fluid := exampleFluid()
fmt.Println(fluid.Residual.Check())
```

```text
<nil>
```

### Fluid::check

**In plain words:** Checks all of the data that you supply for a substance. Use this when you load a new model.

**Call:** `func (f Fluid[T]) Check() error`

**Inputs:** none.

**Result:** `OK(())` if the model passes the mathematical checks.

**Errors:** A constant is not finite and positive, `RhoMax <= RhoCrit`, or a coefficient fails its check; returns `InvalidInput`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Checks the eight constants, the density limit, the ideal part and the residual part in that order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
fluid := exampleFluid()
fmt.Println(fluid.Check())
```

```text
<nil>
```

### Derivs::zero

**In plain words:** Makes an empty set of energy contributions. Use it as a starting point when you add model terms.

**Call:** `func DerivsZero[T Float]() Derivs[T]`

**Inputs:** none.

**Result:** A `Derivs` with six zeros, without units.

**Errors:** Never; this method does not return an error. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Sets each field to zero.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
z := helmholtz.DerivsZero[float64]()
fmt.Println(z.ToArray())
```

```text
[0 0 0 0 0 0]
```

### Derivs::plus

**In plain words:** Combines two contributions to energy and its rates of change. Use it when both contributions describe the same conditions.

**Call:** `func (d Derivs[T]) Plus(v Derivs[T]) Derivs[T]`

**Inputs:** none.

**Result:** A `Derivs` with corresponding fields added.

**Errors:** It returns no error; NaN and overflow pass into the result. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Adds each pair of corresponding fields.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
a := helmholtz.Derivs[float64]{A: 1, AD: 2}
b := helmholtz.Derivs[float64]{A: 0.5, AT: 3}
fmt.Println(a.Plus(b).ToArray())
```

```text
[1.5 2 3 0 0 0]
```

### Derivs::to_array

**In plain words:** Puts the six energy values into a fixed list. Use it to pass them to code that reads values in order.

**Call:** `func (d Derivs[T]) ToArray() [6]T`

**Inputs:** none.

**Result:** Six numbers in `A, AD, AT, ADd, ADt, ATt` order, without units.

**Errors:** Never; values are copied without checks. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Copies fields in the stated order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
d := helmholtz.Derivs[float64]{A: 1, AD: 2, AT: 3, ADd: 4, ADt: 5, ATt: 6}
fmt.Println(d.ToArray())
```

```text
[1 2 3 4 5 6]
```

### `Alpha0`

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Call:** `func Alpha0[T Float](ideal *Ideal[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ideal` | `*Ideal[T]` | - | The ideal-gas part of the model | must pass `Ideal.Check` |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.Alpha0(&fluid.Ideal, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("alpha0 = %.10g\n", v.A)
```

```text
alpha0 = -0.9896246281
```

### `Alphar`

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Call:** `func Alphar[T Float](res *Residual[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `Delta = Tau = 1`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `res` | `*Residual[T]` | - | The residual part of the model | must pass `Residual.Check` |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.Alphar(&fluid.Residual, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("alphar = %.10g\n", v.A)
```

```text
alphar = -0.3733297538
```

### `PowerTerms`

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `func PowerTerms[T Float](terms []PowerTerm[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.PowerTerms(fluid.Residual.Power, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("power sum = %.10g\n", v.A)
```

```text
power sum = -0.3733297538
```

### `GaussTerms`

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `func GaussTerms[T Float](terms []GaussTerm[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
terms := []helmholtz.GaussTerm[float64]{{N: 0.3, D: 3, T: 0, Eta: 0.5, Beta: 0, Gamma: 1, Epsilon: 2}}
v, err := helmholtz.GaussTerms(terms, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("gauss sum = %.10g\n", v.A)
```

```text
gauss sum = 0.01217446753
```

### `NonanalyticTerms`

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `func NonanalyticTerms[T Float](terms []NonAnalyticTerm[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `Delta = Tau = 1`, gives `NoValue`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `bigA, bigB, bigC, bigD`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
terms := []helmholtz.NonAnalyticTerm[float64]{{N: -0.01, A: 3.5, B: 0.9, Beta: 0.3, BigA: 0.3, BigB: 0.2, BigC: 30, BigD: 1}}
v, err := helmholtz.NonanalyticTerms(terms, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("nonanalytic sum = %.10g\n", v.A)
```

```text
nonanalytic sum = -1.932400663e-07
```

### `DoubleExpTerms`

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `func DoubleExpTerms[T Float](terms []DoubleExpTerm[T], delta, tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `delta` | `T` | 1 (reduced) | Reduced density, `rho/RhoRed` | finite; > 0 for `Alpha0`, >= 0 for residual terms |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
terms := []helmholtz.DoubleExpTerm[float64]{{N: 0.01, D: 2, T: 1, Ld: 1, Gd: 0.5, Lt: 1, Gt: 0.5}}
v, err := helmholtz.DoubleExpTerms(terms, 0.5, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("double exponential sum = %.10g\n", v.A)
```

```text
double exponential sum = 0.001044091554
```

### `SinhCoshTerms`

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Call:** `func SinhCoshTerms[T Float](sinh, cosh []PlanckEinstein[T], tau T) (Derivs[T], error)`

**Inputs:** see the table below.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sinh` | `[]PlanckEinstein[T]` | - | Sinh terms | finite fields |
| `cosh` | `[]PlanckEinstein[T]` | - | Cosh terms | finite fields |
| `tau` | `T` | 1 (reduced) | Reduced inverse temperature, `TRed/t` | finite, > 0 |

Rules for these inputs, in the words of the shared page: `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Example:**

```go
sinh := []helmholtz.PlanckEinstein[float64]{{V: 1.2, Theta: 1.8}}
cosh := []helmholtz.PlanckEinstein[float64]{{V: 0.6, Theta: 4.7}}
v, err := helmholtz.SinhCoshTerms(sinh, cosh, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("sinh/cosh sum = %.10g\n", v.A)
```

```text
sinh/cosh sum = -1.013539756
```

### `NewState`

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Call:** `func NewState[T Float](fluid *Fluid[T], t, rho T) (State[T], error)`

**Inputs:** see the table below.

**Result:** A `State`: `P` in Pa; `Z` without units; `U, H, A, G` in J/mol; `S, Cv, Cp` in J/(mol K); `W` in m/s; `DpDrho` in Pa m³/mol; `DpDt` in Pa/K; `LnPhi` without units.

**Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `rho` | `T` | mol/m^3 | Molar density | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rhoMax` check here).

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
if err != nil {
	panic(err)
}
fmt.Printf("pressure = %.10g Pa\n", v.P)
fmt.Printf("enthalpy = %.10g J/mol\n", v.H)
```

```text
pressure = 156325.3745 Pa
enthalpy = 8405.151725 J/mol
```

### `NewStateDerived`

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Call:** `func NewStateDerived[T Float](fluid *Fluid[T], t, rho T) (StateDerived[T], error)`

**Inputs:** see the table below.

**Result:** A `StateDerived`: `KappaT, KappaS` in 1/Pa; `AlphaP` in 1/K; `MuJt` in K/Pa; `Gamma, KappaIsentropic` without units.

**Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Calls `state`, then calculates the six response properties from its values.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `rho` | `T` | mol/m^3 | Molar density | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rhoMax` check here).

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewStateDerived(&fluid, 202.226654052734375, 0.51786041259765625)
if err != nil {
	panic(err)
}
fmt.Printf("isothermal compressibility = %.10g 1/Pa\n", v.KappaT)
```

```text
isothermal compressibility = 0.001149511248 1/Pa
```

### State::to_array

**In plain words:** Puts a set of state properties into a fixed list. Use it to pass results to code that reads values in order.

**Call:** `func (s State[T]) ToArray() [13]T`

**Inputs:** none.

**Result:** Thirteen values in `P, Z, U, H, S, A, G, Cv, Cp, W, DpDrho, DpDt, LnPhi` order; units are those of `State`.

**Errors:** Never; values are copied without checks. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Copies the fields in the stated order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
if err != nil {
	panic(err)
}
a := v.ToArray()
fmt.Printf("%d numbers; first (P) = %.10g\n", len(a), a[0])
```

```text
13 numbers; first (P) = 156325.3745
```

### StateDerived::to_array

**In plain words:** Puts the six response properties into a fixed list. Use it when your output code needs a fixed field order.

**Call:** `func (s StateDerived[T]) ToArray() [6]T`

**Inputs:** none.

**Result:** Six values in `KappaT, AlphaP, MuJt, KappaS, Gamma, KappaIsentropic` order; units are those of `StateDerived`.

**Errors:** Never; values are copied without checks. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Copies the fields in the stated order.

None. Only the receiver (the value you call it on) is used.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewStateDerived(&fluid, 202.226654052734375, 0.51786041259765625)
if err != nil {
	panic(err)
}
a := v.ToArray()
fmt.Printf("%d numbers; first (KappaT) = %.10g\n", len(a), a[0])
```

```text
6 numbers; first (KappaT) = 0.001149511248
```

### `DensityPt`

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Call:** `func DensityPt[T Float](fluid *Fluid[T], p, t T, phase Phase) (T, error)`

**Inputs:** see the table below.

**Result:** Molar density in mol/m³ within `(0, RhoMax]`; an unavailable requested branch can fall back to the other.

**Errors:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |
| `phase` | `Phase` | - | Root choice: `PhaseLiquid`, `PhaseVapor` or `PhaseStable` | one of the three values |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.DensityPt(&fluid, 156325.375, 283.1173095703125, helmholtz.PhaseLiquid)
if err != nil {
	panic(err)
}
fmt.Printf("density = %.10g mol/m^3\n", v)
```

```text
density = 9075.341587 mol/m^3
```

### `SpinodalDensities`

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Call:** `func SpinodalDensities[T Float](fluid *Fluid[T], t T) ([2]T, error)`

**Inputs:** see the table below.

**Result:** Two densities in mol/m³, least then greatest; searches from `RhoMax` times 2 to the power -40 up to `RhoMax`.

**Errors:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.SpinodalDensities(&fluid, 283.1173095703125)
if err != nil {
	panic(err)
}
fmt.Printf("spinodal densities = %.10g mol/m^3\n", v)
```

```text
spinodal densities = [1189.143409 7323.705223] mol/m^3
```

### `FlashPt`

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Call:** `func FlashPt[T Float](fluid *Fluid[T], p, t T) (PtFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `FlashPt` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**Errors:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.FlashPt(&fluid, 156325.375, 283.1173095703125)
if err != nil {
	panic(err)
}
fmt.Printf("phase = %s; density = %.10g mol/m^3\n", v.Phase, v.Rho)
```

```text
phase = Vapor; density = 68.78966838 mol/m^3
```

### `SaturationT`

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Call:** `func SaturationT[T Float](fluid *Fluid[T], t, rhoL0, vaporStart T) (Saturation[T], error)`

**Inputs:** see the table below.

**Result:** A `Saturation` with `P` in Pa, `RhoL, RhoV` in mol/m³, and an iteration count from 1 to 100.

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vaporStart` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.TCrit`, in K; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.SaturationT(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.10g Pa; rho_l = %.10g; rho_v = %.10g mol/m^3\n", v.P, v.RhoL, v.RhoV)
```

```text
p = 521084.5735 Pa; rho_l = 9098.425765; rho_v = 252.9958163 mol/m^3
```

### `NewSaturationP`

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Call:** `func NewSaturationP[T Float](fluid *Fluid[T], p, t0, rhoL0, vaporStart T) (SaturationP[T], error)`

**Inputs:** see the table below.

**Result:** A `SaturationP` with `T` in K, `RhoL, RhoV` in mol/m³, and an iteration count from 1 to 100.

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `t0` | `T` | K | Start guess for the temperature | finite, 0 < t0 < `TCrit` |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vaporStart` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.PCrit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.TCrit`, in K; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewSaturationP(&fluid, 521084.5735207405, 283.1173095703125, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.10g K; rho_l = %.10g; rho_v = %.10g mol/m^3\n", v.T, v.RhoL, v.RhoV)
```

```text
t = 283.1173096 K; rho_l = 9098.425765; rho_v = 252.9958163 mol/m^3
```

### `NewVaporization`

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Call:** `func NewVaporization[T Float](fluid *Fluid[T], t, rhoL0, rhoV0 T) (Vaporization[T], error)`

**Inputs:** see the table below.

**Result:** A `Vaporization` with saturation values, `Dh` in J/mol, `Ds` in J/(mol K), and `DpDt` in Pa/K.

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `rhoV0` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.TCrit`, in K; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewVaporization(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("dh = %.10g J/mol; dp/dt = %.10g Pa/K\n", v.Dh, v.DpDt)
```

```text
dh = 14602.60774 J/mol; dp/dt = 13422.22902 Pa/K
```

### `NewSaturationSlopes`

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Call:** `func NewSaturationSlopes[T Float](fluid *Fluid[T], t, liquid0, vapor0 T) (SaturationSlopes[T], error)`

**Inputs:** see the table below.

**Result:** A `SaturationSlopes` with vaporization values, `DrhoLDt, DrhoVDt` in mol/(m³ K), `DhLDt, DhVDt, CSatL, CSatV` in J/(mol K).

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `liquid0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vapor0` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `liquid0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.TCrit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.NewSaturationSlopes(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("liquid density slope = %.10g mol/(m^3 K)\n", v.DrhoLDt)
```

```text
liquid density slope = -15.26444005 mol/(m^3 K)
```

### `FlashPh`

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `func FlashPh[T Float](fluid *Fluid[T], p, h, tLo, tHi T) (PxFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `PXFLash` with `T` in K, `Rho` in mol/m³ and optional molar vapor `Quality` without units; `None` means a single phase.

**Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `h` | `T` | J/mol | Target molar enthalpy | finite |
| `tLo` | `T` | K | Low end of the temperature range | finite, > 0 |
| `tHi` | `T` | K | High end of the temperature range | finite, above `tLo` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `tLo`, `tHi`: finite bracket temperatures in K with `0 < tLo < tHi`.

**Example:**

```go
fluid := exampleFluid()
s, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
if err != nil {
	panic(err)
}
v, err := helmholtz.FlashPh(&fluid, s.P, s.H, 150.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.10g K; density = %.10g mol/m^3; two phase = %t\n", v.T, v.Rho, v.Quality != nil)
```

```text
t = 243.7522595 K; density = 419.9926531 mol/m^3; two phase = true
```

### `FlashPs`

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `func FlashPs[T Float](fluid *Fluid[T], p, s, tLo, tHi T) (PxFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `PXFLash` with `T` in K, `Rho` in mol/m³ and optional molar vapor `Quality` without units; `None` means a single phase.

**Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `s` | `T` | J/(mol K) | Target molar entropy | finite |
| `tLo` | `T` | K | Low end of the temperature range | finite, > 0 |
| `tHi` | `T` | K | High end of the temperature range | finite, above `tLo` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `tLo`, `tHi`: finite bracket temperatures in K with `0 < tLo < tHi`.

**Example:**

```go
fluid := exampleFluid()
st, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
if err != nil {
	panic(err)
}
v, err := helmholtz.FlashPs(&fluid, st.P, st.S, 150.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.10g K; density = %.10g mol/m^3; two phase = %t\n", v.T, v.Rho, v.Quality != nil)
```

```text
t = 243.7522595 K; density = 450.8046298 mol/m^3; two phase = true
```

### `FlashTq`

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Call:** `func FlashTq[T Float](fluid *Fluid[T], t, quality, rhoL0, vaporStart T) (QualityFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `QualityFlash`: `T` in K; `P` in Pa; `RhoL, RhoV, Rho` in mol/m³; `U, H` in J/mol; `S` in J/(mol K).

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `quality` | `T` | 1 | Vapor fraction of the amount of substance | finite, 0 to 1 |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vaporStart` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.TCrit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.FlashTq(&fluid, 283.1173095703125, 0.5, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.10g Pa; bulk density = %.10g mol/m^3\n", v.P, v.Rho)
```

```text
p = 521084.5735 Pa; bulk density = 492.302402 mol/m^3
```

### `FlashPq`

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Call:** `func FlashPq[T Float](fluid *Fluid[T], p, quality, t0, rhoL0, vaporStart T) (QualityFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `QualityFlash`: `T` in K; `P` in Pa; `RhoL, RhoV, Rho` in mol/m³; `U, H` in J/mol; `S` in J/(mol K).

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `p` | `T` | Pa | Pressure | finite, > 0 |
| `quality` | `T` | 1 | Vapor fraction of the amount of substance | finite, 0 to 1 |
| `t0` | `T` | K | Start guess for the temperature | finite, 0 < t0 < `TCrit` |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vaporStart` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.PCrit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.TCrit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.FlashPq(&fluid, 521084.5735207405, 0.5, 283.1173095703125, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.10g K; bulk density = %.10g mol/m^3\n", v.T, v.Rho)
```

```text
t = 283.1173096 K; bulk density = 492.302402 mol/m^3
```

### `FlashTrho`

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Call:** `func FlashTrho[T Float](fluid *Fluid[T], t, rho, rhoL0, vaporStart T) (DensityFlash[T], error)`

**Inputs:** see the table below.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `State` and `FlashTq`.

**Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |
| `rho` | `T` | mol/m^3 | Molar density | finite, > 0 |
| `rhoL0` | `T` | mol/m^3 | Start guess for the liquid density | finite, > 0, close to the answer |
| `vaporStart` | `T` | mol/m^3 | Start guess for the vapor density | finite, > 0, below `rhoL0` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rhoL0`: finite liquid start density > 0 mol/m³; `vaporStart`: finite vapor start density with `0 < vaporStart < rhoL0`, in mol/m³ (reported as `rhoV0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.FlashTrho(&fluid, 283.1173095703125, 5000.0, 9540.697265625, 228.3997344970703)
if err != nil {
	panic(err)
}
fmt.Printf("kind = %d; quality = %.10g\n", v.Kind, v.Quality)
```

```text
kind = 1; quality = 0.02344452622
```

### `AncillaryPressure`

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `func AncillaryPressure[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Scales the exponential of a power sum by critical pressure.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `pCrit` | `T` | Pa | Critical pressure | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `pCrit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
if err != nil {
	panic(err)
}
fmt.Printf("pressure = %.10g Pa\n", v)
```

```text
pressure = 1.033121627e-23 Pa
```

### `AncillaryLiquidDensity`

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `func AncillaryLiquidDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Scales one plus a power sum by critical density.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `rhoCrit` | `T` | mol/m^3 | Critical density | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `rhoCrit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryLiquidDensity(terms, 400.0, 5000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("liquid density = %.10g mol/m^3\n", v)
```

```text
liquid density = -1764.648438 mol/m^3
```

### `AncillaryVaporDensity`

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `func AncillaryVaporDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Scales the exponential of a power sum by critical density.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `rhoCrit` | `T` | mol/m^3 | Critical density | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `rhoCrit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryVaporDensity(terms, 400.0, 5000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("vapor density = %.10g mol/m^3\n", v)
```

```text
vapor density = 1292.409396 mol/m^3
```

### `AncillaryPressureDt`

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Call:** `func AncillaryPressureDt[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Temperature slope in Pa/K.

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `pCrit` | `T` | Pa | Critical pressure | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `pCrit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryPressureDt(terms, 400.0, 4000000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("pressure slope = %.10g Pa/K\n", v)
```

```text
pressure slope = 15614.73024 Pa/K
```

### `AncillaryLiquidDensityDt`

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Call:** `func AncillaryLiquidDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Temperature slope in mol/(m³ K).

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `rhoCrit` | `T` | mol/m^3 | Critical density | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `rhoCrit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryLiquidDensityDt(terms, 400.0, 5000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("liquid density slope = %.10g mol/(m^3 K)\n", v)
```

```text
liquid density slope = 66.35742188 mol/(m^3 K)
```

### `AncillaryVaporDensityDt`

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Call:** `func AncillaryVaporDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Temperature slope in mol/(m³ K).

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `rhoCrit` | `T` | mol/m^3 | Critical density | finite, > 0 |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `rhoCrit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryVaporDensityDt(terms, 400.0, 5000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("vapor density slope = %.10g mol/(m^3 K)\n", v)
```

```text
vapor density slope = 17.1521911 mol/(m^3 K)
```

### `SurfaceTension`

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Call:** `func SurfaceTension[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Surface tension in N/m; zero at the critical temperature.

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Adds powers of the reduced distance below the critical temperature in list order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `tCrit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.SurfaceTension(terms, 400.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("surface tension = %.10g N/m\n", v)
```

```text
surface tension = -1.352929688 N/m
```

### `SurfaceTensionDt`

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Call:** `func SurfaceTensionDt[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error)`

**Inputs:** see the table below.

**Result:** Surface-tension slope in N/(m K).

**Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Differentiates the power sum with respect to temperature.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `tCrit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= tCrit`, in K.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.SurfaceTensionDt(terms, 400.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("surface tension slope = %.10g N/(m K)\n", v)
```

```text
surface tension slope = 0.01327148437 N/(m K)
```

### `AncillaryTemperature`

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Call:** `func AncillaryTemperature[T Float](terms []AncillaryTerm[T], tCrit, pCrit, tMin, p T) (T, error)`

**Inputs:** see the table below.

**Result:** Estimated temperature in K within `[TMin, TCrit]`.

**Errors:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `slice of term structs` | - | The terms to add up | every field finite; see the function text |
| `tCrit` | `T` | K | Critical temperature | finite, > 0; `t` must not exceed it |
| `pCrit` | `T` | Pa | Critical pressure | finite, > 0 |
| `tMin` | `T` | K | Lowest temperature of the search | finite, > 0 |
| `p` | `T` | Pa | Pressure | finite, > 0 |

Rules for these inputs, in the words of the shared page: `terms`: ancillary terms under the shared rules; `tCrit`: finite critical temperature > 0 K; `pCrit`: finite critical pressure > 0 Pa; `tMin`: finite lower bracket temperature with `0 < tMin < tCrit`, in K; `p`: finite target pressure with `0 < p < pCrit`, in Pa. The pressure fit must increase across the interval.

**Example:**

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
v, err := helmholtz.AncillaryTemperature(terms, 400.0, 4000000.0, 100.0, 1000000.0)
if err != nil {
	panic(err)
}
fmt.Printf("temperature = %.10g K\n", v)
```

```text
temperature = 318.7546694 K
```

### `SaturationPFromAncillary`

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Call:** `func SaturationPFromAncillary[T Float](fluid *Fluid[T], pressure, liquid, vapor []AncillaryTerm[T], tMin, p T) (SaturationP[T], error)`

**Inputs:** see the table below.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `pressure` | `[]AncillaryTerm[T]` | - | Terms of the pressure fit | finite fields |
| `liquid` | `[]AncillaryTerm[T]` | - | Terms of the liquid density fit | finite fields |
| `vapor` | `[]AncillaryTerm[T]` | - | Terms of the vapor density fit | finite fields |
| `tMin` | `T` | K | Lowest temperature of the search | finite, > 0 |
| `p` | `T` | Pa | Pressure | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `tMin`: finite lower bracket temperature with `0 < tMin < fluid.TCrit`, in K; `p`: finite target pressure with `0 < p < fluid.PCrit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Example:**

```go
fluid := exampleFluid()
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
liquid := []helmholtz.AncillaryTerm[float64]{{N: 1.0, T: 0.35}, {N: 0.44, T: 0.8}, {N: -0.17, T: 2.0}}
vapor := []helmholtz.AncillaryTerm[float64]{{N: -2.5, T: 0.38}, {N: -6.0, T: 1.2}, {N: -15.0, T: 3.0}}
v, err := helmholtz.SaturationPFromAncillary(&fluid, terms, liquid, vapor, 121.33599090576172, 22852.16720677706)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.10g K\n", v.T)
```

```text
t = 202.2266541 K
```

### `VirialB`

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Call:** `func VirialB[T Float](f *Fluid[T], t T) (T, error)`

**Inputs:** see the table below.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.VirialB(&fluid, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("B = %.10g m^3/mol\n", v)
```

```text
B = -0.0004587461579 m^3/mol
```

### `VirialC`

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Call:** `func VirialC[T Float](f *Fluid[T], t T) (T, error)`

**Inputs:** see the table below.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.VirialC(&fluid, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("C = %.10g m^6/mol^2\n", v)
```

```text
C = 4.551111009e-08 m^6/mol^2
```

### `VirialBDt`

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Call:** `func VirialBDt[T Float](f *Fluid[T], t T) (T, error)`

**Inputs:** see the table below.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.VirialBDt(&fluid, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("dB/dT = %.10g m^3/(mol K)\n", v)
```

```text
dB/dT = 2.617681994e-06 m^3/(mol K)
```

### `JouleThomsonZeroDensity`

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Call:** `func JouleThomsonZeroDensity[T Float](f *Fluid[T], t T) (T, error)`

**Inputs:** see the table below.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `t` | `T` | K | Temperature | finite, > 0 |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.JouleThomsonZeroDensity(&fluid, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("coefficient = %.10g K/Pa\n", v)
```

```text
coefficient = 3.476974551e-05 K/Pa
```

### `BoyleTemperature`

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Call:** `func BoyleTemperature[T Float](f *Fluid[T], lo, hi T) (T, error)`

**Inputs:** see the table below.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `lo` | `T` | K | Low end of the temperature range | finite, > 0 |
| `hi` | `T` | K | High end of the temperature range | finite, above `lo` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `tLo`, `tHi`: finite bracket temperatures in K with `0 < tLo < tHi`; the target must change sign or be zero at an endpoint.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.BoyleTemperature(&fluid, 100.0, 2000.0)
if err != nil {
	panic(err)
}
fmt.Printf("Boyle temperature = %.10g K\n", v)
```

```text
Boyle temperature = 1436.345394 K
```

### `JouleThomsonInversionZeroDensity`

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Call:** `func JouleThomsonInversionZeroDensity[T Float](f *Fluid[T], lo, hi T) (T, error)`

**Inputs:** see the table below.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). Test the error with `errors.Is(err, helmholtz.ErrInvalidInput)` (or `ErrNoValue`, `ErrNoConvergence`). To correct it, read `Reason` (and `Name` for invalid input) and change that input.

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | `*Fluid[T]` | - | The model of one substance | must pass `Fluid.Check` |
| `lo` | `T` | K | Low end of the temperature range | finite, > 0 |
| `hi` | `T` | K | High end of the temperature range | finite, above `lo` |

Rules for these inputs, in the words of the shared page: `fluid`: a model under the shared fluid rules; `tLo`, `tHi`: finite bracket temperatures in K with `0 < tLo < tHi`; the target must change sign or be zero at an endpoint.

**Example:**

```go
fluid := exampleFluid()
v, err := helmholtz.JouleThomsonInversionZeroDensity(&fluid, 100.0, 4000.0)
if err != nil {
	panic(err)
}
fmt.Printf("inversion temperature = %.10g K\n", v)
```

```text
inversion temperature = 2500.775259 K
```

## Errors

A function that can fail returns `(value, error)`. Check the error before you use the value.
There are three kinds of error:

| Error value | Error type | Meaning | What to correct |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` (fields `Name`, `Reason`) | An argument or a coefficient is not valid. | Change the input named in `Name`. |
| `ErrNoValue` | `*NoValueError` (field `Reason`) | The result is not finite, the state is unstable, or a root is missing. | Move the inputs into the range of the model. |
| `ErrNoConvergence` | `*NoConvergenceError` (field `Reason`) | The solver ran out of steps or its step was rejected. | Give start values that are closer to the answer. |

- Test the kind with `errors.Is(err, helmholtz.ErrInvalidInput)`. It also works on wrapped errors.
- Read the fields with `errors.As(err, &input)`, where `input` has the type `*helmholtz.InvalidInputError`.
- The texts are `invalid input {name}: {reason}`, `no value: {reason}` and `no convergence: {reason}`.
- There is no shared error state. Each call returns its own error.

## Number types

- `Float` is the type set `~float32 | ~float64`. Each generic function takes one type `T` for all its numbers.
- Use the same precision for the coefficients and the arguments.
- Go computes `float32` transcendental functions in `float64` and rounds the result. Go results can differ from Rust results in the last bits.
- Slices of coefficients are shared with the library during a call. Do not change them while a call runs.

## Accuracy

The Go results were compared with a reference that uses 60 decimal digits. The comparison covers the same table rows as the Rust tests, for `float64` and `float32`. A second check uses textbook formulas in `float64`.

- The report covers 53 functions. For each function and number type it gives the rows and the expected errors.
- Each row has a bound of `k * eps * scale`. Here `eps` is the machine epsilon of the type, `scale` is the size of the terms in the formula, and `k` is the bound factor of the row set.
- Each largest error in the report is a multiple of `eps * scale` and stays inside its bound `k`.
- All measurements use made-up coefficients. They show that the numbers agree. They do not show accuracy for a real fluid.

The full table is in the [validation report](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/validation-report.json).

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `density_pt_u` | Not in this language: the measured-input form has a separate binding task. |
| `virial_b_u` | Not in this language: the measured-input form has a separate binding task. |
| `virial_c_u` | Not in this language: the measured-input form has a separate binding task. |
| `joule_thomson_zero_density_u` | Not in this language: the measured-input form has a separate binding task. |
| `ancillary_temperature_u` | Not in this language: the measured-input form has a separate binding task. |


## Release notes

Newest first. Only changes that a Go user can see are listed.

The Go version is the version of the Rust crate.
Release tags have the form `go/vX.Y.Z`, such as `go/v0.1.2`.
Version zero (v0) makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md) for the Go release history.

### 0.1.2

- First Go release. Use the module install command in [Install](#install).

### 0.1.1

- Before the first Go release, builds used a checkout.
- The other languages are released too: Rust, Python and JavaScript.

### 0.1.0

- Calculate pressure, energy, entropy, heat capacities and sound speed from temperature and density.
- Find liquid or vapor density from pressure and temperature. Get the stable state and its phase with `FlashPt`.
- Find the pressure at which a liquid boils at a given temperature. Find the boiling temperature at a given pressure.
- Estimate boiling pressure and liquid and vapor densities from your own fitted data.
- Calculate low-density gas corrections and find the Boyle temperature.
- Evaluate the ideal-gas and residual energy parts and their first and second rates of change.
- Use `float32` or `float64` numbers. Supply your own fluid model. The package includes no data for real fluids.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Read the [package documentation](https://pkg.go.dev/ricemath.com/helmholtz)
and the [Go guide](https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/go.md).
See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute.

The licence is MIT OR Apache-2.0. Choose either licence.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) in this folder.

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Technical notes

These notes are for maintainers.

### The tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, reading
coefficient sets from `tests/fixtures/cases.tsv`. Additional generated tables
in `tests/data/` are replayed in both the `.tsv` and `_f32.tsv` versions:
`sinh_cosh`, `double_exp`, `state_derived`, `vaporization`,
`saturation_slopes`, `ancillary_slopes`, `flash_px`,
`flash_quality`, `flash_trho` and `virial_dt`. Replays check route O values,
route X where present, row tolerances, expected errors, and route P monotonicity;
property tests cover identities and limits.

Run the complete project check from the checkout root:

```sh
tools/gate.sh
```

The Go steps use these commands (run in `go/` unless noted):

```sh
go build ./...
go vet ./...
# From the checkout root; both must print nothing:
gofumpt -l go
goimports -l go
# Back in go/:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` uses [.golangci.yml](.golangci.yml). The gate sets
`GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`, clears `GOFLAGS`, and checks
that no `require` or `go.sum` exists in the library module. Optional tools print
SKIPPED when absent. Without a C compiler it runs tests without the race detector.
The cross builds include big-endian linux/s390x; they build rather than run tests.

To check just the examples and document:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

### Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes the
`float32` transcendental operations in `float64` before rounding. Results can
differ in their last bits; Go results are not guaranteed bit-identical to Rust.
The Go tests hold every result within the tolerance of its fixture row, using
the same bounds as the Rust tests: `|y - o| <= k * eps * scale`. These checks
on made-up models establish numerical agreement, not real-fluid accuracy.

Products that feed a sum are written `T(x*y) + z`: the explicit conversion
rounds the product so an architecture cannot fuse that expression into an FMA.
Explicit fused operations, where called for, are separate from this rule.

### The cgo package

Import `ricemath.com/helmholtz/cgo` as `helmholtzcgo`; first build with `cargo build --release -p ricemath-helmholtz-capi`.
The 16 numerical wrappers give Rust results through the C library, sharing `helmholtz` signatures, types and errors. Unsuffixed wrappers use `float64`; `F32` wrappers use `float32`. Each call owns its error detail; each C array allows 64 terms. The package comment lists pure-Go-only functions.
With `CGO_ENABLED=0`, only documentation builds. Choose pure Go by default for all 37 functions and portability; choose cgo for Rust result bits with a matching static library and C compiler.
One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/`, CPU model Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| FlashPtGo | 56215 |
| FlashPtCgo | 96960 |
| AncillaryPressureGo | 7667 |
| AncillaryPressureCgo | 38343 |

Single-iteration measurements include the shared reflection harness, call and marshaling overhead; they do not establish steady-state performance.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
