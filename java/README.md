# Helmholtz for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate the properties of liquids and gases.
Supply your own fluid model. No data for real substances are included.
The package is `com.ricemath.helmholtz`. It calls the C shared library through Java's Foreign Function and Memory API.
It needs JDK 22 or newer and no third-party package.

## Install

Until then, build it from the source. Run these steps from the repository root (the package is not on Maven Central yet):

```sh
cargo build --release -p ricemath-helmholtz-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/helmholtz/*.java
jar --create --file target/ricemath-helmholtz.jar -C target/java .
```

Add `target/ricemath-helmholtz.jar` to your class path. Start Java with
`-Dricemath.helmholtz.lib=/absolute/path/to/target/release/<C library file>`
and `--enable-native-access=ALL-UNNAMED`.

When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-helmholtz</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or to Gradle:

```groovy
implementation 'com.ricemath:ricemath-helmholtz:0.1.2'
```

The jar includes C libraries for Linux (x86_64 and aarch64, glibc),
macOS (x86_64 and aarch64), and Windows (x86_64).
Windows aarch64 is not bundled. No separate C installation is needed on these platforms.
Enable native access with `--enable-native-access=ALL-UNNAMED`.
The loader extracts `native/<os>-<arch>/<file>` to a private temporary directory for the process;
it closes the library and removes that directory on normal JVM shutdown.
Abrupt process termination can leave the temporary directory behind.

For another platform or an explicit library build, set
`-Dricemath.helmholtz.lib=/absolute/path/to/the/file`.
The loader tries this property, then `RICEMATH_HELMHOLTZ_LIB`, the jar,
and the system library path. Missing-library errors name the platform and this property.
Older jar resource paths under `com/ricemath/helmholtz/native/` remain supported.
The OS names are `linux`, `macos`, and `windows`; processor names are `x86_64` and `aarch64`.

To compile the source locally from the repository root:

```sh
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/helmholtz/*.java
```

Add `target/java` to your application's class path and use an explicit C library path.

## Example

Save this complete program as `Example.java`. The coefficients describe a made-up model.

```java
import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.HelmholtzException;

public class Example {
    public static void main(String[] args) {
        var ideal = new Helmholtz.Ideal(0, 0, 1,
            new Helmholtz.IdealPower[0], new Helmholtz.PlanckEinstein[0]);
        System.out.println("reduced energy = " + Helmholtz.alpha0(ideal, 1.0, 1.0).a());
        try {
            Helmholtz.alpha0(ideal, 0.0, 1.0);
        } catch (HelmholtzException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
```

```sh
javac --release 22 -cp target/java Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib=/absolute/path/to/libricemath_helmholtz_capi.so -cp target/java:. Example
```

```text
reduced energy = 0.0
INVALID_INPUT: delta
```

## Ordinary water

Call `Helmholtz.waterViscosity(t, rho)` for viscosity in Pa s and
`Helmholtz.waterConductivity(t, rho)` for conductivity in W/(m K).
Temperature is in K and must be finite and positive. Density is **kg/m³**,
finite and nonnegative. These calls omit critical enhancement.

For enhancement, call `waterViscosityEnhanced(t, rho, drhoDp, drhoDpRef)` or
`waterConductivityEnhanced(t, rho, critical)`. `WaterConductivityCritical`
holds `cp`, `cv` in J/(kg K), `viscosity` in Pa s, `drhoDp`, and `drhoDpRef`
in kg/(m³ Pa). Supply stable water EOS values; cp >= cv > 0, viscosity > 0,
and derivatives >= 0. The reference derivative is at 970.644 K and the same density.
Pressure limits and phase stability are caller checks; no water EOS is supplied.

Call `meltingPressure(ice, t)` for melting pressure in Pa,
`meltingRange(ice)` for a `MeltingRangeValues(lo, hi)` in K, and
`sublimationPressure(t)` for ice Ih sublimation pressure in Pa (50–273.16 K).
Ice codes are 0 Ih, 1 III, 2 V, 3 VI, and 4 VII. Melting temperatures must
lie within the returned inclusive range.

All calls also accept float inputs; use `WaterConductivityCriticalF32` for
float enhancement. For a float range use `meltingRange(ice, 0f)`; the second
argument selects float precision and its value is ignored.
Invalid inputs throw `HelmholtzException` with kind `INVALID_INPUT` and the
argument position and field. A nonfinite result gives `NO_VALUE`.
See the [water reference tests](src/test/java/WaterTest.java) for both precisions.

## Measured inputs

Plain calls do not change. The first example above and every plain call in this file give the same results, with the same signatures and errors, as before. The overloads below are an addition.

This program calls the same method twice, first with plain numbers and then with a `Measured` input (value and standard deviation). The value of the second result is bit for bit the plain result.

```java
import com.ricemath.helmholtz.Helmholtz;
import com.ricemath.helmholtz.Measured;
import com.ricemath.helmholtz.Uncertain;
import java.util.Locale;

/** The same calculation with plain numbers and with a measured input. */
public final class UncertainExample {
    private UncertainExample() { }
    /** Print results. @param args unused */
    public static void main(String[] args) {
        double plain = Helmholtz.sublimationPressure(230.0);
        Uncertain measured = Helmholtz.sublimationPressure(new Measured(230.0, 0.5));
        System.out.printf(Locale.ROOT, "plain = %.12g Pa%n", plain);
        System.out.printf(Locale.ROOT, "measured = %.12g Pa +- %.6g Pa%n", measured.value(), measured.stdDev());
        System.out.println("same value = " + (Double.doubleToLongBits(plain) == Double.doubleToLongBits(measured.value())));
    }
}
```

The repository gate runs the program `java/src/test/java/UncertainExample.java` and checks this output:

```text
plain = 8.94735274019 Pa
measured = 8.94735274019 Pa +- 0.520128 Pa
same value = true
```

Each in-scope method has a same-name overload that takes one `Measured` argument per numeric input, in plain-call order, and returns an `Uncertain` result. The `...Propagate` form takes the value and standard deviation arrays and an optional correlation matrix (`null` is identity). Both call the C `_propagate` export. A `near_limit` result shows in `warnings()` and `toString()` and writes one `System.Logger` WARNING. Native errors raise `HelmholtzException`.

- `ancillaryPressure(...)` and `ancillaryPressurePropagate(...)`: measured inputs t.
- `ancillaryPressureDt(...)` and `ancillaryPressureDtPropagate(...)`: measured inputs t.
- `ancillaryLiquidDensity(...)` and `ancillaryLiquidDensityPropagate(...)`: measured inputs t.
- `ancillaryLiquidDensityDt(...)` and `ancillaryLiquidDensityDtPropagate(...)`: measured inputs t.
- `ancillaryVaporDensity(...)` and `ancillaryVaporDensityPropagate(...)`: measured inputs t.
- `ancillaryVaporDensityDt(...)` and `ancillaryVaporDensityDtPropagate(...)`: measured inputs t.
- `surfaceTension(...)` and `surfaceTensionPropagate(...)`: measured inputs t.
- `surfaceTensionDt(...)` and `surfaceTensionDtPropagate(...)`: measured inputs t.
- `waterViscosity(...)` and `waterViscosityPropagate(...)`: measured inputs t, rho.
- `waterViscosityEnhanced(...)` and `waterViscosityEnhancedPropagate(...)`: measured inputs t, rho, drhoDp, drhoDpRef.
- `waterConductivity(...)` and `waterConductivityPropagate(...)`: measured inputs t, rho.
- `waterConductivityEnhanced(...)` and `waterConductivityEnhancedPropagate(...)`: measured inputs t, rho, cp, cv, viscosity, drhoDp, drhoDpRef.
- `meltingPressure(...)` and `meltingPressurePropagate(...)`: measured inputs t.
- `sublimationPressure(...)` and `sublimationPressurePropagate(...)`: measured inputs t.

## Errors and memory

A rejected calculation throws the unchecked `HelmholtzException`.
`kind()` returns `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
`field()` names the model field or scalar; `reason()` explains the rejection.
`position()` is the zero-based position in the C signature, or -1 if absent.
`set()` is the C detail mask: 1 expected count, 2 found count, 4 index,
8 expected scalar, and 16 found scalar.
Read the corresponding `expected()`, `found()`, `index()`, `expectedValue()`, and `foundValue()` only when its bit is set.
Counts and indices use Java `long` with unsigned interpretation.
No numeric status is returned by a calculation.

Each call uses a confined arena and copies all model inputs.
No result retains native memory. Independent calls can run on different threads.
Do not change input arrays while a call reads them. Composition and derivative arrays must have equal lengths.
Derivative output arrays change only on success. Units are molar SI:
K, mol/m³, Pa, J/mol, J/(mol K), kg/mol and m/s.
Reduced inputs and energy derivatives are dimensionless.

## Functions

Methods are static on `Helmholtz`, with lowerCamelCase names.
For every C `_f32` function, use the overload with `float` scalars and `F32` records.
Slices use arrays of records, `double[]`, or `float[]`; slice lengths are inferred.
Results use Java records with lowerCamelCase accessors, or a scalar `double` or `float`.
Integer term exponents and phase codes use `int`. Phase 0 is liquid, 1 vapor and 2 stable;
flash phase 2 means supercritical.
There are no callback functions in the C header.
All 93 C exports are available; there are no C function exceptions.
`errorKind(code)` returns an enum, `errorKindName(code)` returns its native name,
and `version()` returns the loaded C library's version.

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite

These Rust-only helpers have no C export. Use Java record accessors and standard Java math for these operations.

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.


### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

**Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.


### powerTerms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.


### gaussTerms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.


### nonanalyticTerms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.


### doubleExpTerms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Evaluates each term and its expanded derivatives, then adds them in list order.


### reducingGerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: four positive parameters for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds the pure-component parts and the GERG-2008 pair parts, written from recall and not checked against the paper.


### reducingLj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pure`: critical temperature (K) and molar density (mol/m^3) of each component; `pairs`: `zeta_t` (K) and `zeta_v` (m^3/mol) for each pair; `dt_dx`, `drho_dx`: output lists with one entry per component.

**Result:** A `Reducing` with `t_r` (K) and `rho_r` (mol/m^3); the lists receive their rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite and positive (`NoValue`).

**Method:** Adds mole-fraction averages and a product term for each pair, written from recall and not checked against the papers.


### mixtureAlpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Inputs:** `x`: mole fractions; `components`: critical values and equation parts of each component; `reducing`: from a reducing function; `delta`, `tau`: finite positive reduced density and inverse temperature; `ideal_dx`, `residual_dx`: output lists with one entry per component.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds each component's energy weighted by its mole fraction, plus the ideal mixing term.


### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Inputs:** `x`: mole fractions >= 0 that sum to 1; `pairs`: for each pair, a finite factor `f` without units and its lists of terms; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units; `dx`: output list with one entry per component.

**Result:** A `Derivs` with the departure energy and its five partial derivatives, without units; `dx` receives the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Adds, for each pair, the two mole fractions times the factor times the pair's terms, written from recall and not checked against the paper.


### mixtureAlphaDeparture

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Inputs:** The inputs of `mixture_alpha`, and `pairs` as for `departure`.

**Result:** A `MixtureAlpha` with ideal and residual parts, without units; the lists receive the rates of change with each mole fraction.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a result is not finite (`NoValue`).

**Method:** Works out `mixture_alpha`, then adds the departure energy to the residual part.


### sinhCoshTerms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

**Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.


### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

**Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.


### stateDerived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

**Method:** Calls `state`, then calculates the six response properties from its values.


### densityPt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

**Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.


### spinodalDensities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

**Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.


### flashPt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

**Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.


### criticalPoint

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.


### saturationTFromAncillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

**Method:** Evaluates both density fits, then runs `saturation_t`.


### saturationTFromSpinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

**Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.


### saturationT

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.


### saturationP

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

**Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.


### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

**Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.


### saturationSlopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

**Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.


### flashPh

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.


### flashPs

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

**Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.


### flashTq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at temperature, then combines the two states by their mole fractions.


### flashPq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

**Method:** Solves saturation at pressure, then combines the two states by their mole fractions.


### flashTrho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

**Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.


### ancillaryPressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical pressure.


### ancillaryLiquidDensity

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales one plus a power sum by critical density.


### ancillaryVaporDensity

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Scales the exponential of a power sum by critical density.


### ancillaryPressureDt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.


### ancillaryLiquidDensityDt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.


### ancillaryVaporDensityDt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the fitted power sum and applies the scale and exponential factors.


### surfaceTension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

**Method:** Adds powers of the reduced distance below the critical temperature in list order.


### surfaceTensionDt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

**Method:** Differentiates the power sum with respect to temperature.


### ancillaryTemperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

**Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.


### saturationPFromAncillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

**Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.


### virialB

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.


### virialC

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.


### virialBDt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.


### jouleThomsonZeroDensity

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

**Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.


### boyleTemperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.


### jouleThomsonInversionZeroDensity

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

**Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.


## C function signatures

The following list maps every export to its Java method and inputs. Record field names match the C data model in lowerCamelCase.
The function descriptions above give the units and results.

- `Derivs alpha0(Ideal ideal, double delta, double tau)`
- `DerivsF32 alpha0(IdealF32 ideal, float delta, float tau)`
- `Derivs alphar(Residual residual, double delta, double tau)`
- `DerivsF32 alphar(ResidualF32 residual, float delta, float tau)`
- `Derivs powerTerms(PowerTerm[] terms, double delta, double tau)`
- `DerivsF32 powerTerms(PowerTermF32[] terms, float delta, float tau)`
- `Derivs gaussTerms(GaussTerm[] terms, double delta, double tau)`
- `DerivsF32 gaussTerms(GaussTermF32[] terms, float delta, float tau)`
- `Derivs nonanalyticTerms(NonanalyticTerm[] terms, double delta, double tau)`
- `DerivsF32 nonanalyticTerms(NonanalyticTermF32[] terms, float delta, float tau)`
- `HelmholtzException.Kind errorKind(int code)`
- `String errorKindName(int code)`
- `String version()`
- `double ancillaryPressure(AncillaryTerm[] terms, double tCrit, double pCrit, double t)`
- `double ancillaryLiquidDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t)`
- `double ancillaryVaporDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t)`
- `StateValues state(Fluid fluid, double t, double rho)`
- `double densityPt(Fluid fluid, double p, double t, int phase)`
- `FlashValues flashPt(Fluid fluid, double p, double t)`
- `SaturationValues saturationT(Fluid fluid, double t, double rhoL0, double vaporStart)`
- `SaturationPValues saturationP(Fluid fluid, double p, double t0, double rhoL0, double vaporStart)`
- `double virialB(Fluid fluid, double t)`
- `double virialC(Fluid fluid, double t)`
- `double boyleTemperature(Fluid fluid, double tLo, double tHi)`
- `float ancillaryPressure(AncillaryTermF32[] terms, float tCrit, float pCrit, float t)`
- `float ancillaryLiquidDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t)`
- `float ancillaryVaporDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t)`
- `StateValuesF32 state(FluidF32 fluid, float t, float rho)`
- `float densityPt(FluidF32 fluid, float p, float t, int phase)`
- `FlashValuesF32 flashPt(FluidF32 fluid, float p, float t)`
- `SaturationValuesF32 saturationT(FluidF32 fluid, float t, float rhoL0, float vaporStart)`
- `SaturationPValuesF32 saturationP(FluidF32 fluid, float p, float t0, float rhoL0, float vaporStart)`
- `float virialB(FluidF32 fluid, float t)`
- `float virialC(FluidF32 fluid, float t)`
- `float boyleTemperature(FluidF32 fluid, float tLo, float tHi)`
- `double surfaceTension(AncillaryTerm[] terms, double tCrit, double t)`
- `double surfaceTensionDt(AncillaryTerm[] terms, double tCrit, double t)`
- `double ancillaryPressureDt(AncillaryTerm[] terms, double tCrit, double pCrit, double t)`
- `double ancillaryLiquidDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t)`
- `double ancillaryVaporDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t)`
- `double ancillaryTemperature(AncillaryTerm[] terms, double tCrit, double pCrit, double tMin, double p)`
- `Derivs sinhCoshTerms(PlanckEinstein[] sinh, PlanckEinstein[] cosh, double tau)`
- `Derivs doubleExpTerms(DoubleExpTerm[] terms, double delta, double tau)`
- `Spinodal spinodalDensities(Fluid fluid, double t)`
- `SaturationPValues saturationPFromAncillary(Fluid fluid, AncillaryTerm[] pressure, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double tMin, double p)`
- `float surfaceTension(AncillaryTermF32[] terms, float tCrit, float t)`
- `float surfaceTensionDt(AncillaryTermF32[] terms, float tCrit, float t)`
- `float ancillaryPressureDt(AncillaryTermF32[] terms, float tCrit, float pCrit, float t)`
- `float ancillaryLiquidDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t)`
- `float ancillaryVaporDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t)`
- `float ancillaryTemperature(AncillaryTermF32[] terms, float tCrit, float pCrit, float tMin, float p)`
- `DerivsF32 sinhCoshTerms(PlanckEinsteinF32[] sinh, PlanckEinsteinF32[] cosh, float tau)`
- `DerivsF32 doubleExpTerms(DoubleExpTermF32[] terms, float delta, float tau)`
- `SpinodalF32 spinodalDensities(FluidF32 fluid, float t)`
- `SaturationPValuesF32 saturationPFromAncillary(FluidF32 fluid, AncillaryTermF32[] pressure, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float tMin, float p)`
- `CriticalPointValues criticalPoint(Fluid fluid, double t0, double rho0)`
- `SaturationValues saturationTFromAncillary(Fluid fluid, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double t)`
- `SaturationValues saturationTFromSpinodal(Fluid fluid, double t)`
- `CriticalPointValuesF32 criticalPoint(FluidF32 fluid, float t0, float rho0)`
- `SaturationValuesF32 saturationTFromAncillary(FluidF32 fluid, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float t)`
- `SaturationValuesF32 saturationTFromSpinodal(FluidF32 fluid, float t)`
- `StateDerivedValues stateDerived(Fluid fluid, double t, double rho)`
- `VaporizationValues vaporization(Fluid fluid, double t, double rhoL0, double rhoV0)`
- `SaturationSlopesValues saturationSlopes(Fluid fluid, double t, double liquid0, double vapor0)`
- `PxFlash flashPh(Fluid fluid, double p, double h, double tLo, double tHi)`
- `PxFlash flashPs(Fluid fluid, double p, double s, double tLo, double tHi)`
- `QualityFlash flashTq(Fluid fluid, double t, double quality, double rhoL0, double vaporStart)`
- `QualityFlash flashPq(Fluid fluid, double p, double quality, double t0, double rhoL0, double vaporStart)`
- `DensityFlash flashTrho(Fluid fluid, double t, double rho, double rhoL0, double vaporStart)`
- `double virialBDt(Fluid fluid, double t)`
- `double jouleThomsonZeroDensity(Fluid fluid, double t)`
- `double jouleThomsonInversionZeroDensity(Fluid fluid, double tLo, double tHi)`
- `StateDerivedValuesF32 stateDerived(FluidF32 fluid, float t, float rho)`
- `VaporizationValuesF32 vaporization(FluidF32 fluid, float t, float rhoL0, float rhoV0)`
- `SaturationSlopesValuesF32 saturationSlopes(FluidF32 fluid, float t, float liquid0, float vapor0)`
- `PxFlashF32 flashPh(FluidF32 fluid, float p, float h, float tLo, float tHi)`
- `PxFlashF32 flashPs(FluidF32 fluid, float p, float s, float tLo, float tHi)`
- `QualityFlashF32 flashTq(FluidF32 fluid, float t, float quality, float rhoL0, float vaporStart)`
- `QualityFlashF32 flashPq(FluidF32 fluid, float p, float quality, float t0, float rhoL0, float vaporStart)`
- `DensityFlashF32 flashTrho(FluidF32 fluid, float t, float rho, float rhoL0, float vaporStart)`
- `float virialBDt(FluidF32 fluid, float t)`
- `float jouleThomsonZeroDensity(FluidF32 fluid, float t)`
- `float jouleThomsonInversionZeroDensity(FluidF32 fluid, float tLo, float tHi)`
- `Reducing reducingGerg(double[] x, PureCritical[] pure, GergPair[] pairs, double[] dtDx, double[] drhoDx)`
- `ReducingF32 reducingGerg(float[] x, PureCriticalF32[] pure, GergPairF32[] pairs, float[] dtDx, float[] drhoDx)`
- `Reducing reducingLj(double[] x, PureCritical[] pure, LjPair[] pairs, double[] dtDx, double[] drhoDx)`
- `ReducingF32 reducingLj(float[] x, PureCriticalF32[] pure, LjPairF32[] pairs, float[] dtDx, float[] drhoDx)`
- `MixtureValues mixtureAlpha(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx)`
- `MixtureValuesF32 mixtureAlpha(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx)`
- `Derivs departure(double[] x, DeparturePair[] pairs, double delta, double tau, double[] dx)`
- `DerivsF32 departure(float[] x, DeparturePairF32[] pairs, float delta, float tau, float[] dx)`
- `MixtureValues mixtureAlphaDeparture(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx, DeparturePair[] pairs)`
- `MixtureValuesF32 mixtureAlphaDeparture(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx, DeparturePairF32[] pairs)`

## Water example

Run this example from the repository root. The enhancement inputs are illustrative
caller data, not a water EOS calculation. Base calls come before enhanced calls.

```java
import com.ricemath.helmholtz.Helmholtz;
import java.util.Locale;

/** Ordinary-water calls in mass SI units. */
public final class WaterExample {
    private WaterExample() { }
    /** Print results. @param args unused */
    public static void main(String[] args) {
        System.out.printf(Locale.ROOT, "viscosity = %.12g Pa s%n", Helmholtz.waterViscosity(298.15, 998.0));
        System.out.printf(Locale.ROOT, "enhanced viscosity = %.12g Pa s%n", Helmholtz.waterViscosityEnhanced(298.15, 998.0, 0.0, 0.0));
        System.out.printf(Locale.ROOT, "conductivity = %.12g W/(m K)%n", Helmholtz.waterConductivity(298.15, 998.0));
        var critical = new Helmholtz.WaterConductivityCritical(4200, 4000, .001, 0, 0);
        System.out.printf(Locale.ROOT, "enhanced conductivity = %.12g W/(m K)%n", Helmholtz.waterConductivityEnhanced(298.15, 998.0, critical));
        System.out.printf(Locale.ROOT, "melting pressure = %.12g Pa%n", Helmholtz.meltingPressure(0, 260.0));
        var range = Helmholtz.meltingRange(0);
        System.out.printf(Locale.ROOT, "melting range = %.12g to %.12g K%n", range.lo(), range.hi());
        System.out.printf(Locale.ROOT, "sublimation pressure = %.12g Pa%n", Helmholtz.sublimationPressure(230.0));
    }
}
```

Output (checked by the gate):

```text
viscosity = 0.000889735100150 Pa s
enhanced viscosity = 0.000889735100150 Pa s
conductivity = 0.607712867588 W/(m K)
enhanced conductivity = 0.607712867588 W/(m K)
melting pressure = 138268113.002 Pa
melting range = 251.165000000 to 273.160000000 K
sublimation pressure = 8.94735274019 Pa
```

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

Version 0.1.2: Java 22 FFM support for both float precisions, pure-fluid calculations and mixture calculations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
