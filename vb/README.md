# Helmholtz for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

Helmholtz calculates the properties of liquids and gases from Helmholtz-energy models of a fluid: pressure, density, saturation, viscosity, melting pressure and more. This page is for VB.NET with .NET 10 or later. A Visual Basic program calls the assembly `RiceMath.Helmholtz`, which is the C# assembly of this project. The assembly calls the native library of this project. It has no other package.

VBA in Office (Excel macros) is not covered by this page. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md).

## Install

Build it from the source. Run these steps from the repository root:

1. Build the C library: `cargo build --release -p ricemath-helmholtz-capi`
2. In your project file, add a project reference to the C# project: `<ProjectReference Include="csharp/src/RiceMath.Helmholtz.csproj" />` (use the path from your project to that file).
3. Set the environment variable `RICEMATH_HELMHOLTZ_LIB` to the full path of the built C library in `target/release/` (`libricemath_helmholtz_capi.so` on Linux, `libricemath_helmholtz_capi.dylib` on macOS, `ricemath_helmholtz_capi.dll` on Windows).

The loader order is: the file named by `RICEMATH_HELMHOLTZ_LIB`, then the system search path. If none works, the error message names the variable and the file name.

## Example

```vbnet
Imports System
Imports System.Globalization
Imports RiceMath.Helmholtz

Public Module Program
    Public Sub Main()
        Dim c = CultureInfo.InvariantCulture
        Console.WriteLine("viscosity = " & Helmholtz.WaterViscosity(298.15, 998.0).ToString("G12", c) & " Pa s")
        Console.WriteLine("conductivity = " & Helmholtz.WaterConductivity(298.15, 998.0).ToString("G12", c) & " W/(m K)")
        Console.WriteLine("melting pressure = " & Helmholtz.MeltingPressure(0, 260.0).ToString("G12", c) & " Pa")
        Dim range = Helmholtz.MeltingRange(0)
        Console.WriteLine("melting range = " & range.Lo.ToString("G12", c) & " to " & range.Hi.ToString("G12", c) & " K")
        Dim result = Helmholtz.WaterViscosity(New Measured(298.15, 0.1), New Measured(998.0, 0.5))
        Console.WriteLine("uncertain viscosity = " & result.Value.ToString("G12", c) & " +/- " & result.StdDev.ToString("G6", c) & " Pa s")
        Try
            Helmholtz.WaterViscosity(-1.0, 998.0)
        Catch failure As HelmholtzException
            Console.WriteLine("error kind = " & failure.Kind.ToString() & ", field = " & failure.Field)
        End Try
    End Sub
End Module
```

The program prints:

```text
viscosity = 0.00088973510015 Pa s
conductivity = 0.607712867588 W/(m K)
melting pressure = 138268113.002 Pa
melting range = 251.165 to 273.16 K
uncertain viscosity = 0.00088973510015 +/- 2.03505E-06 Pa s
error kind = InvalidInput, field = t
```

## Errors

Each method throws one exception class, `HelmholtzException`. Its property `Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. Its property `Field` is the name of the input that the library rejected (`field = t` in the example above). The other properties give more details: `InputPosition`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue` and `Reason`. The library never returns a status number to you, and the process does not stop.

```vbnet
Try
    Helmholtz.WaterViscosity(-1.0, 998.0)
Catch failure As HelmholtzException
    Console.WriteLine(failure.Kind.ToString() & " in " & failure.Field)
End Try
```

## Numbers with an uncertainty

Plain calls do not change. To get an uncertainty, give each input as one `Measured(value, stdDev)`, in the order of the plain method. `Measured.Exact(x)` is an input with no uncertainty. The uncertain method has the same name and returns a `MeasuredResult` with `Value` (the same bits as the plain result), `StdDev`, `Gradient` and `Warnings`. A standard deviation has the unit of its input. A temperature deviation is a difference.

The example above prints `uncertain viscosity` with its standard deviation. A warning `near_limit` tells you that the nominal value plus or minus two standard deviations leaves the range of an input. You still get the full result, and `ToString()` shows the warning. A standard deviation that is negative, infinite or NaN throws `HelmholtzException`.

## Calling conventions

- Each method has a PascalCase name, as in C#. The `Double` form is the default; an overload with `Single` exists where the library has both forms.
- A C struct result is a record structure with read-only properties.
- A list of terms is an array (`PowerTerm()`) or a `ReadOnlySpan(Of Double)`.
- A C callback is a delegate. If your delegate throws, the assembly stops the solve and throws the same exception again.

## Function table

Each line is one function. The names are the method names of the assembly. The sections after the table give inputs, results and errors for each function.

| Function | What it does |
| --- | --- |
| `Alpha0` | Finds the ideal-gas part of a substance model and how it changes. |
| `Alphar` | Finds the energy change caused by interactions between molecules. |
| `AncillaryLiquidDensity` | Estimates boiling liquid density from your fitted coefficients. |
| `AncillaryLiquidDensityDt` | Finds how a fitted boiling liquid density changes with temperature. |
| `AncillaryPressure` | Estimates boiling pressure from your fitted coefficients. |
| `AncillaryPressureDt` | Finds how a fitted boiling pressure changes with temperature. |
| `AncillaryTemperature` | Finds a boiling temperature from a fitted pressure curve. |
| `AncillaryVaporDensity` | Estimates boiling vapor density from your fitted coefficients. |
| `AncillaryVaporDensityDt` | Finds how a fitted boiling vapor density changes with temperature. |
| `BoyleTemperature` | Finds a temperature where the first low-density correction to ideal-gas behavior is zero. |
| `CriticalPoint` | Finds the critical point, where liquid and vapor become the same. |
| `DensityPt` | Finds how much substance fits in a unit of space at a known pressure and temperature. |
| `Departure` | Finds the extra energy that comes from the way pairs of components interact in a mixture. |
| `DoubleExpTerms` | Finds the contribution of density- and temperature-damped terms to energy and its rates of change. |
| `FlashPh` | Finds temperature and density from pressure and enthalpy. |
| `FlashPq` | Finds the properties of a boiling mixture when you know its pressure and vapor amount. |
| `FlashPs` | Finds temperature and density from pressure and entropy. |
| `FlashPt` | Finds the stable state when you know pressure and temperature. |
| `FlashTq` | Finds the properties of a boiling mixture when you know its temperature and vapor amount. |
| `FlashTrho` | Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. |
| `GaussTerms` | Finds the contribution of bell-shaped terms to energy and its rates of change. |
| `JouleThomsonInversionZeroDensity` | Finds where a very dilute gas changes between cooling and warming during a pressure drop. |
| `JouleThomsonZeroDensity` | Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. |
| `MeltingPressure` | Finds the pressure at which ordinary water ice melts at a given temperature. |
| `MeltingRange` | Gives the lowest and highest temperature for which the melting curve of an ice form is valid. |
| `MixtureAlpha` | Finds the reduced energy of a mixture and its rates of change, without a departure term. |
| `MixtureAlphaDeparture` | Finds the reduced energy of a mixture and its rates of change, with a departure term. |
| `NonanalyticTerms` | Finds the contribution of critical-region terms to energy and its rates of change. |
| `PowerTerms` | Finds the contribution of power terms to energy and its rates of change. |
| `ReducingGerg` | Finds the scaling temperature and density of a mixture with the GERG-2008 rules. |
| `ReducingLj` | Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. |
| `SaturationP` | Finds the boiling temperature at a given pressure. |
| `SaturationPFromAncillary` | Finds a boiling state at a known pressure with fitted curves to supply the starting values. |
| `SaturationSlopes` | Finds how liquid and vapor properties change as the boiling temperature changes. |
| `SaturationT` | Finds the pressure at which a liquid boils at a given temperature. |
| `SaturationTFromAncillary` | Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. |
| `SaturationTFromSpinodal` | Finds the liquid and vapor that coexist at a temperature without any start from you. |
| `SinhCoshTerms` | Finds extra ideal-gas energy terms used by some substance models. |
| `SpinodalDensities` | Finds the density limits of the region where a uniform fluid loses mechanical stability. |
| `State` | Finds pressure and other properties when you know temperature and density. |
| `StateDerived` | Finds how a substance responds to changes in temperature and pressure. |
| `SublimationPressure` | Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature. |
| `SurfaceTension` | Estimates the force along a liquid surface from your fitted data. |
| `SurfaceTensionDt` | Finds how surface tension changes as temperature rises. |
| `Vaporization` | Finds the heat needed to turn liquid into vapor at its boiling point. |
| `Version` | Calls the library function `rm_helmholtz_version` of the C library. |
| `VirialB` | Finds the first correction to ideal-gas behavior as density rises. |
| `VirialBDt` | Finds how the first low-density gas correction changes with temperature. |
| `VirialC` | Finds the next correction to ideal-gas behavior at low density. |
| `WaterConductivity` | Finds how well ordinary water conducts heat, without the extra effect near its critical point. |
| `WaterConductivityEnhanced` | Finds how well ordinary water conducts heat, including the extra effect near its critical point. |
| `WaterViscosity` | Finds how strongly ordinary water resists flow, without the extra effect near its critical point. |
| `WaterViscosityEnhanced` | Finds how strongly ordinary water resists flow, including the extra effect near its critical point. |


## Functions

Not in this language: Derivs::plus, Derivs::to_array, Derivs::zero, Float::abs, Float::exp, Float::exp_m1, Float::from_f64, Float::from_u32, Float::is_finite, Float::ln, Float::ln_1p, Float::mul_add, Float::powf, Float::powi, Float::sqrt, Float::to_f64, Fluid::check, Ideal::check, Residual::check, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, batch_kernel, gerg_terms, surface_tension_batch

These Rust helpers have no method because the C library has no function for them: Rust number-type helpers, record helpers that C# gives you with the record type, and calculations that the C library does not export.


All values are in SI units (kelvin, pascal, kg/m3, J/kg) unless a description says that they are reduced and have no units.

### Alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### Alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

### AncillaryLiquidDensity

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### AncillaryLiquidDensityDt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### AncillaryPressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### AncillaryPressureDt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### AncillaryTemperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval. An overload with `float` is available.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

### AncillaryVaporDensity

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### AncillaryVaporDensityDt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### BoyleTemperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. An overload with `float` is available.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

### CriticalPoint

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`. An overload with `float` is available.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

### DensityPt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units. An overload with `float` is available.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

### Departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component. An overload with `float` is available.

**Result:** A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

### DoubleExpTerms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### FlashPh

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. An overload with `float` is available.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

### FlashPq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. An overload with `float` is available.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

### FlashPs

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`. An overload with `float` is available.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

### FlashPt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

### FlashTq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. An overload with `float` is available.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

### FlashTrho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature. An overload with `float` is available.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

### GaussTerms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### JouleThomsonInversionZeroDensity

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint. An overload with `float` is available.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

### JouleThomsonZeroDensity

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### MeltingPressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Inputs:** ice, one of Ih, III, V, VI, VII; t in K, finite and inside the range given by `melting_range` for that ice form. An overload with `float` is available.

**Result:** Melting pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

### MeltingRange

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Inputs:** ice, one of Ih, III, V, VI, VII. An overload with `float` is available.

**Result:** Lowest and highest temperature in K.

**It fails when:** It does not fail.

### MixtureAlpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Inputs:** `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component. An overload with `float` is available.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

### MixtureAlphaDeparture

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`. An overload with `float` is available.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

### NonanalyticTerms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

### PowerTerms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### ReducingGerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component. An overload with `float` is available.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

### ReducingLj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component. An overload with `float` is available.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

### SaturationP

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. An overload with `float` is available.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

### SaturationPFromAncillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts. An overload with `float` is available.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

### SaturationSlopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence. An overload with `float` is available.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

### SaturationT

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. An overload with `float` is available.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

### SaturationTFromAncillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature. An overload with `float` is available.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

### SaturationTFromSpinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature. An overload with `float` is available.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

### SinhCoshTerms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units. An overload with `float` is available.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### SpinodalDensities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

### State

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). An overload with `float` is available.

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

### StateDerived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here). An overload with `float` is available.

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

### SublimationPressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Inputs:** t in K, finite, from 50 K to 273.16 K. An overload with `float` is available.

**Result:** Sublimation pressure in Pa.

**It fails when:** A `t` that is not finite or is outside the range returns `InvalidInput`; a result that is not finite returns `NoValue`.

### SurfaceTension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### SurfaceTensionDt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K. An overload with `float` is available.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### Vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. An overload with `float` is available.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

### Version

**In plain words:** Calls the library function `rm_helmholtz_version` of the C library.

**Inputs:** The arguments of the method, in the order of its signature: none.

**Result:** A `string`.

**It fails when:** The library rejects an input or finds no value; the method then throws `HelmholtzException`.

### VirialB

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### VirialBDt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### VirialC

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K. An overload with `float` is available.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### WaterConductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs. An overload with `float` is available.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

### WaterConductivityEnhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; critical holds cp >= cv > 0 in J/(kg K), viscosity > 0 in Pa s, and both density-pressure derivatives >= 0 in kg/(m³ Pa). All finite. The caller checks pressure and phase against the physical range in the module docs. An overload with `float` is available.

**Result:** Conductivity in W/(m K).

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

### WaterViscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0. All finite. The caller checks pressure and phase against the physical range in the module docs. An overload with `float` is available.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

### WaterViscosityEnhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Inputs:** t in K > 0; rho in kg/m³ >= 0; drho_dp and drho_dp_ref in kg/(m³ Pa) >= 0, at t and 970.644 K at the same density. All finite. The caller checks pressure and phase against the physical range in the module docs. An overload with `float` is available.

**Result:** Viscosity in Pa s.

**It fails when:** Invalid arguments return `InvalidInput`; nonpositive or nonfinite computed results return `NoValue`.

## Other languages on the same assembly

F#:

```fsharp
open RiceMath.Helmholtz

let mu = Helmholtz.WaterViscosity(298.15, 998.0)
printfn "viscosity = %g Pa s" mu
```

Visual Basic:

```vb
Imports RiceMath.Helmholtz

Module Demo
    Sub Main()
        Dim mu As Double = Helmholtz.WaterViscosity(298.15, 998.0)
        Console.WriteLine("viscosity = " & mu.ToString("G12", Globalization.CultureInfo.InvariantCulture) & " Pa s")
    End Sub
End Module
```

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
