# Go library

`go/` is the pure Go port of every public numerical function of the Rust crate.
It uses the standard library only. Fluid coefficients are caller data: no real
fluid coefficient set comes with the library. The examples use made-up test
coefficients and make no claim about a real fluid; see [PLAN.md](../PLAN.md).

## Status

| Go part | Content | Status |
|---|---|---|
| 1 | Module, float helpers, errors and fluid types | Done |
| 2 | Ideal and residual derivatives | Done |
| 3 | State and response properties | Done |
| 4 | Density and spinodal solvers | Done |
| 5 | Saturation at temperature and coexistence slopes | Done |
| 6 | Saturation at pressure and ancillary equations | Done |
| 7 | Flash and virial functions; all 37 numerical functions covered | Done |
| 8 | This document and checked examples | Done |
| 9 | cgo package | Done |

## Use

The module path is `ricemath.com/helmholtz`; its package
name is `helmholtz`. Use Go 1.24 or newer. The package has no third-party module
dependencies and needs no C compiler for ordinary builds.

Install from the module proxy in your application's module:

```sh
go get ricemath.com/helmholtz@latest
```

See the [Go user page](../go/README.md) for complete programs and setup links.

Import it with:

```go
import helmholtz "ricemath.com/helmholtz"
```

Supply coefficients in `Fluid[float64]` or `Fluid[float32]`, including its `Ideal`
and `Residual` slices. Use consistent precisions for coefficients and arguments.
Fallible functions return `(value, error)`; check the error before using the value.
Solvers need caller bounds or start densities as described by their Go comments.
The mathematical input checks do not certify the physical accuracy or validity
range of a caller's model. Keep shared coefficient slices immutable during calls.

## API

`Float` is the type set `~float32 | ~float64`, accepting both built-in precisions
and named types with those underlying types. Floating-point types below take a
`[T Float]` parameter. Go uses exported field names, for example `TRed`, `RhoRed`,
`PCrit`, `MolarMass`, and derivative fields `A`, `AD`, `AT`, `ADd`, `ADt`, `ATt`.
Rust coefficient slices become Go slices. Arguments follow the Rust order;
`vaporStart` corresponds to Rust's `rho_v0`.

| Rust function | Go function | Result and units |
|---|---|---|
| `alpha0` | `Alpha0` | `Derivs`, dimensionless |
| `sinh_cosh_terms` | `SinhCoshTerms` | `Derivs`, dimensionless |
| `power_terms` | `PowerTerms` | `Derivs`, dimensionless |
| `gauss_terms` | `GaussTerms` | `Derivs`, dimensionless |
| `nonanalytic_terms` | `NonanalyticTerms` | `Derivs`, dimensionless |
| `double_exp_terms` | `DoubleExpTerms` | `Derivs`, dimensionless |
| `alphar` | `Alphar` | `Derivs`, dimensionless |
| `state` | `NewState` | `State`, molar SI |
| `state_derived` | `NewStateDerived` | `StateDerived`, responses below |
| `density_pt` | `DensityPt` | Density, mol/m^3 |
| `spinodal_densities` | `SpinodalDensities` | Two densities, mol/m^3 |
| `melting_range` | `MeltingRange` | Two numbers `lo, hi`, K; `IceForm` input (`IceIh` to `IceVII`). Example: `MeltingRange(IceIh)` gives `251.165 273.16`. |
| `melting_pressure` | `MeltingPressure` | Pressure, Pa; `IceForm` and t in K; invalid-input error outside the range of the ice form. |
| `sublimation_pressure` | `SublimationPressure` | Pressure of ice Ih, Pa, for t from 50 K to 273.16 K. |
| `water_viscosity` | `WaterViscosity` | Viscosity, Pa s, for t in K and rho in kg/m^3 (IAPWS R12-08). |
| `water_viscosity_enhanced` | `WaterViscosityEnhanced` | Viscosity with the critical enhancement, Pa s; extra inputs `drhoDp` and `drhoDpRef`. |
| `water_conductivity` | `WaterConductivity` | Conductivity, W/(m K), for t in K and rho in kg/m^3 (IAPWS R15-11). |
| `water_conductivity_enhanced` | `WaterConductivityEnhanced` | Conductivity with the critical enhancement, W/(m K); inputs t, rho, cp, cv, viscosity, `drhoDp`, `drhoDpRef`. |
| `saturation_t` | `SaturationT` | `Saturation`, Pa and mol/m^3 |
| `vaporization` | `NewVaporization` | `Vaporization`, latent properties |
| `saturation_slopes` | `NewSaturationSlopes` | `SaturationSlopes`, coexistence derivatives |
| `saturation_p` | `NewSaturationP` | `SaturationP`, K and mol/m^3 |
| `ancillary_temperature` | `AncillaryTemperature` | Temperature, K |
| `saturation_p_from_ancillary` | `SaturationPFromAncillary` | `SaturationP`, K and mol/m^3 |
| `ancillary_pressure` | `AncillaryPressure` | Pressure, Pa |
| `ancillary_liquid_density` | `AncillaryLiquidDensity` | Density, mol/m^3 |
| `ancillary_vapor_density` | `AncillaryVaporDensity` | Density, mol/m^3 |
| `ancillary_pressure_dt` | `AncillaryPressureDt` | Pressure slope, Pa/K |
| `ancillary_liquid_density_dt` | `AncillaryLiquidDensityDt` | Density slope, mol/(m^3 K) |
| `ancillary_vapor_density_dt` | `AncillaryVaporDensityDt` | Density slope, mol/(m^3 K) |
| `surface_tension` | `SurfaceTension` | Surface tension, N/m |
| `surface_tension_dt` | `SurfaceTensionDt` | Surface tension slope, N/(m K) |
| `virial_b` | `VirialB` | B, m^3/mol |
| `virial_c` | `VirialC` | C, m^6/mol^2 |
| `virial_b_dt` | `VirialBDt` | B slope, m^3/(mol K) |
| `boyle_temperature` | `BoyleTemperature` | Temperature, K |
| `joule_thomson_zero_density` | `JouleThomsonZeroDensity` | Coefficient, K/Pa |
| `joule_thomson_inversion_zero_density` | `JouleThomsonInversionZeroDensity` | Temperature, K |
| `flash_pt` | `FlashPt` | `PtFlash`, stable density and state |
| `flash_ph` | `FlashPh` | `PxFlash`, temperature, density, optional quality |
| `flash_ps` | `FlashPs` | `PxFlash`, temperature, density, optional quality |
| `flash_tq` | `FlashTq` | `QualityFlash`, coexistence properties |
| `flash_pq` | `FlashPq` | `QualityFlash`, coexistence properties |
| `flash_trho` | `FlashTrho` | `DensityFlash`, homogeneous or split state |

| Rust type or variant | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Floating-point type constraint |
| `Fluid` | `Fluid` | Caller constants, ideal and residual terms |
| `Ideal` | `Ideal` | Ideal Helmholtz coefficients |
| `IdealPower` | `IdealPower` | Ideal power term |
| `PlanckEinstein` | `PlanckEinstein` | Planck-Einstein or sinh/cosh term |
| `Residual` | `Residual` | Power, Gaussian and non-analytic term slices |
| `PowerTerm` | `PowerTerm` | Polynomial or damped power term |
| `GaussTerm` | `GaussTerm` | Gaussian term |
| `NonAnalyticTerm` | `NonAnalyticTerm` | Non-analytic term |
| `DoubleExpTerm` | `DoubleExpTerm` | Double exponential term |
| `AncillaryTerm` | `AncillaryTerm` | Ancillary power term |
| `Derivs` | `Derivs` | Plain partial derivatives, without delta/tau multipliers |
| `State` | `State` | Thirteen state properties |
| `StateDerived` | `StateDerived` | Six response properties |
| `Saturation` | `Saturation` | Pressure, two densities, iteration count |
| `SaturationP` | `SaturationP` | Temperature, two densities, iteration count |
| `Vaporization` | `Vaporization` | Saturation and latent heat, entropy, pressure slope |
| `SaturationSlopes` | `SaturationSlopes` | Vaporization and coexistence slopes |
| `Phase` | `Phase` | Density root selection |
| `Phase::Liquid` | `PhaseLiquid` | Largest mechanically stable root |
| `Phase::Vapor` | `PhaseVapor` | Smallest mechanically stable root |
| `Phase::Stable` | `PhaseStable` | Least Gibbs energy; vapor on a tie |
| `FlashPhase` | `FlashPhase` | Stable flash phase label |
| `FlashPhase::Liquid` | `FlashPhaseLiquid` | Liquid |
| `FlashPhase::Vapor` | `FlashPhaseVapor` | Vapor |
| `FlashPhase::Supercritical` | `FlashPhaseSupercritical` | Above critical T and p |
| `PtFlash` | `PtFlash` | Density, phase and State |
| `PxFlash` | `PxFlash` | T, density and `Quality *T`; nil means single phase |
| `QualityFlash` | `QualityFlash` | Coexistence properties and bulk density |
| `DensityFlash` | `DensityFlash`, `DensityFlashKind` | Tagged result |
| `DensityFlash::Single` | `DensityFlashSingle`, `NewDensityFlashSingle` | State field |
| `DensityFlash::TwoPhase` | `DensityFlashTwoPhase`, `NewDensityFlashTwoPhase` | Quality and Flash fields |
| `Error` | `error` | Standard Go error interface |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Invalid argument or coefficient |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | No admissible result |
| `Error::NoConvergence` | `NoConvergenceError`, `ErrNoConvergence` | Iteration failure |

`Fluid.Check`, `Ideal.Check` and `Residual.Check` correspond to Rust `check`.
`DerivsZero`, `Derivs.Plus` and `Derivs.ToArray` correspond to `Derivs::zero`,
`plus` and `to_array`. `State.ToArray` and `StateDerived.ToArray` follow field
order. `Phase.String` and `FlashPhase.String` give their phase labels.
`Version` is the version shared with the Rust crate.

Inputs use molar SI: temperature K, density mol/m^3, pressure Pa, gas constant
J/(mol K), and molar mass kg/mol. Reduced `delta = rho/RhoRed` and
`tau = TRed/T` are dimensionless, as are Helmholtz coefficients and derivatives.
`State` has P in Pa; U, H, A and G in J/mol; S, Cv and Cp in J/(mol K);
W in m/s; DpDrho in Pa m^3/mol; DpDt in Pa/K; and dimensionless Z and LnPhi.
`StateDerived` has KappaT and KappaS in 1/Pa, AlphaP in 1/K, MuJt in K/Pa,
and dimensionless Gamma and KappaIsentropic. `Vaporization` has Dh in J/mol,
Ds in J/(mol K), and DpDt in Pa/K. `SaturationSlopes` density derivatives
are mol/(m^3 K), enthalpy derivatives and saturation heat capacities J/(mol K).
Quality is the vapor mole fraction in [0, 1].

`Alpha0` needs positive delta and tau; residual derivatives allow zero delta.
State and solver temperatures, densities and pressures must be finite and
positive where supplied. Saturation needs subcritical inputs and nearby caller
start densities with liquid greater than vapor. Ancillaries require
`0 < T <= TCrit`. Read the Go function comments for full domains and failure
conditions. These functions do not supply an automatic critical-point solve.

## Errors

Use `errors.Is(err, helmholtz.ErrInvalidInput)`, `ErrNoValue` or
`ErrNoConvergence` to classify errors, including wrapped errors. Use `errors.As`
to read a pointer to `InvalidInputError`, `NoValueError` or `NoConvergenceError`.
`InvalidInputError` exposes `Name` and `Reason`; the other types expose `Reason`.
There is no shared error state.

The texts match Rust `Display`, substituting the named fields:

| Error | Text |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| No value | `no value: {reason}` |
| No convergence | `no convergence: {reason}` |

Invalid input identifies the first invalid argument or coefficient field.
No value covers nonfinite results, mechanical instability, or an absent root.
No convergence reports an exhausted or rejected solver iteration. Check each
function's comment for the precise conditions; helper errors propagate.

## Results and bits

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

## Uncertainty

Plain calls do not change: every function above keeps its signature, result type, error text and result bits.
The uncertain forms are extra functions. Each `U` form takes one `Measured` (a value and a standard deviation) for each plain input, in order, and returns an `Uncertain` with the same value bits as the plain call. Each `Propagate` form takes slices of values and standard deviations and an optional correlation matrix (`nil` is independent), and also returns the gradient. The Go port has these forms for every function that the C header `capi/include/ricemath_helmholtz_uncertain.h` lists: the eight ancillary and surface tension functions, `MeltingPressure`, `SublimationPressure` and the four water transport functions, for example `AncillaryPressureU` and `AncillaryPressurePropagate`. A test reads the C header and fails when a function has no Go form. The ice form of `MeltingPressureU` is a plain input, so no corner of two curves lies inside one call.

The plain call and the uncertain call side by side:

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2000000476837158, T: 2.5}, {N: -3.0, T: 5.0}}
plain, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
if err != nil {
	panic(err)
}
u, err := helmholtz.AncillaryPressureU(terms, 400.0, 4000000.0, helmholtz.Measured{Value: 40.0, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("plain = %.10g Pa\n", plain)
fmt.Printf("same value: %v; std_dev > 0: %v\n", u.Value == plain, u.StdDev > 0)
```

```text
plain = 1.033121248e-23 Pa
same value: true; std_dev > 0: true
```

A result near a limit or formula seam has a `near_limit` warning in `Warning` and in `String`, with a nil error.
The same for water, with a measured t and a measured rho:

```go
mu, err := helmholtz.WaterViscosity(400.0, 900.0)
if err != nil {
	panic(err)
}
um, err := helmholtz.WaterViscosityU(helmholtz.Measured{Value: 400.0, StdDev: 0.5}, helmholtz.Measured{Value: 900.0, StdDev: 2.0})
if err != nil {
	panic(err)
}
fmt.Printf("same value: %v; std_dev > 0: %v\n", um.Value == mu, um.StdDev > 0)
```

```text
same value: true; std_dev > 0: true
```

## Tests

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

`golangci-lint` uses [go/.golangci.yml](../go/.golangci.yml). The gate sets
`GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`, clears `GOFLAGS`, and checks
that no `require` or `go.sum` exists in the library module. Optional tools print
SKIPPED when absent. Without a C compiler it runs tests without the race detector.
The cross builds include big-endian linux/s390x; they build rather than run tests.

To check just the examples and document:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

The following two snippets are checked against the marked code in
[go/example_test.go](../go/example_test.go). Place each snippet in a function
with imports `fmt`, `errors` (for the second snippet), and the `helmholtz`
module above. Inputs were copied programmatically from the first successful
`ancillary_pressure` row and first `alpha0` error row (`InvalidInput:delta`)
of `tests/fixtures/values.tsv`, using its made-up coefficient sets.

The same file also has checked `Alpha0` and `DensityPt` examples on their first
successful `values.tsv` rows. `NewStateDerived` uses the first successful row
of `tests/data/state_derived.tsv`, where its reference values are defined.
All numerical output uses ten significant digits.

```go
terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2000000476837158, T: 2.5}, {N: -3.0, T: 5.0}}
p, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
if err != nil {
	panic(err)
}
fmt.Printf("pressure = %.10g Pa\n", p)
```

```go
ideal := helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2000000476837158, Theta: 1.7999999523162842}, {V: 0.6000000238418579, Theta: 4.699999809265137}}}
_, err := helmholtz.Alpha0(&ideal, 0.0, 1.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, helmholtz.ErrInvalidInput))
var input *helmholtz.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("field = %s; reason = %s\n", input.Name, input.Reason)
}
```

Combined output, in snippet order:

<!-- expected output of go/example_test.go -->

```text
pressure = 1.033121248e-23 Pa
invalid input: true
field = delta; reason = must be finite and greater than 0
```

## cgo package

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
