# Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

The Fortran module `ricemath_helmholtz` is a thin layer over the C library.
It calculates the properties of a fluid from your own model, and the properties of ordinary water.
Every function returns a status: 0 is success, any other value is an error code.
On an error the output argument is not changed.

## Install

Build the C library with `cargo build --release -p ricemath-helmholtz-capi`.
Then build the module with the Fortran package manager (fpm) in the `fortran` folder.
Set `LIBRARY_PATH` and `LD_LIBRARY_PATH` to the folder `target/release` so that the linker finds the C library.

```text
cd fortran
LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release fpm test --profile release
```

## Example

This program finds the viscosity of water, the melting range of ice Ih, one melting pressure,
and then one call with a temperature that is too high.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  real(c_double) :: mu, p
  type(rmh_melting_range_values) :: r
  integer(c_int32_t) :: status
  status = rmh_water_viscosity(298.15_c_double, 998.0_c_double, mu)
  print '(a,i0,a,es22.15)', 'status ', status, '  viscosity in Pa s ', mu
  status = rmh_melting_range(0_c_int32_t, r)
  print '(a,i0,2(a,f9.3))', 'status ', status, '  lo ', r%lo, '  hi ', r%hi
  status = rmh_melting_pressure(0_c_int32_t, 260.0_c_double, p)
  print '(a,i0,a,es22.15)', 'status ', status, '  melting pressure in Pa ', p
  status = rmh_melting_pressure(0_c_int32_t, 300.0_c_double, p)
  print '(a,i0,a,i0,a,i0)', 'status ', status, '  kind ', rmh_error_kind(status), '  input position ', rmh_error_position(status)
end program
```

Output:

```text
status 0  viscosity in Pa s  8.897351001498009E-04
status 0  lo   251.165  hi   273.160
status 0  melting pressure in Pa  1.382681130022179E+08
status 513  kind 1  input position 2
```

## Errors

A status of 0 means success.
`rmh_error_kind(status)` gives the kind: 1 for an input that is not valid, 2 for no value, 3 for no convergence, 4 for a null pointer.
`rmh_error_position(status)` gives the place of the input that caused it, counting from 1, or 0 when no input is named.
`rmh_error_kind_name(status)` gives the kind as text.
In the example, status 513 is kind 1 (the input is not valid) at input 2 (the temperature).

## Water

### water_viscosity

**In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

**Call:** `status = rmh_water_viscosity(t, rho, out)`

**Inputs:** `t` in K, above 0; `rho` in kg/m³, 0 or more. All finite. Check pressure and phase yourself.

**Result:** `out`: viscosity in Pa s.

**It fails when:** `t` or `rho` is not valid (kind 1).

### water_viscosity_enhanced

**In plain words:** Finds how strongly ordinary water resists flow, including the extra effect near its critical point.

**Call:** `status = rmh_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref, out)`

**Inputs:** `t` in K; `rho` in kg/m³; `drho_dp` and `drho_dp_ref` in kg/(m³ Pa), 0 or more, at `t` and at 970.644 K for the same density.

**Result:** `out`: viscosity in Pa s.

**It fails when:** An input is not valid (kind 1) or the result is not positive (kind 2).

### water_conductivity

**In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

**Call:** `status = rmh_water_conductivity(t, rho, out)`

**Inputs:** `t` in K, above 0; `rho` in kg/m³, 0 or more.

**Result:** `out`: thermal conductivity in W/(m K).

**It fails when:** `t` or `rho` is not valid (kind 1).

### water_conductivity_enhanced

**In plain words:** Finds how well ordinary water conducts heat, including the extra effect near its critical point.

**Call:** `status = rmh_water_conductivity_enhanced(t, rho, critical, out)`

**Inputs:** `t` in K; `rho` in kg/m³; `critical` is an `rmh_water_conductivity_critical` with `cp` and `cv` in J/(kg K) (`cp` at least `cv`, both above 0), `viscosity` in Pa s and `drho_dp`, `drho_dp_ref` in kg/(m³ Pa).

**Result:** `out`: thermal conductivity in W/(m K).

**It fails when:** An input is not valid (kind 1) or the result is not positive (kind 2).

### melting_pressure

**In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

**Call:** `status = rmh_melting_pressure(ice, t, out)`

**Inputs:** `ice`: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII (`integer(c_int32_t)`); `t` in K, inside the range of `rmh_melting_range`.

**Result:** `out`: melting pressure in Pa.

**It fails when:** `ice` or `t` is not valid (kind 1).

### melting_range

**In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

**Call:** `status = rmh_melting_range(ice, out)`

**Inputs:** `ice` as above.

**Result:** `out` is an `rmh_melting_range_values` with `lo` and `hi`, the lowest and highest temperature in K.

**It fails when:** `ice` is not 0 to 4 (kind 1).

### sublimation_pressure

**In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given temperature.

**Call:** `status = rmh_sublimation_pressure(t, out)`

**Inputs:** `t` in K, from 50 K to 273.16 K.

**Result:** `out`: sublimation pressure in Pa.

**It fails when:** `t` is not valid (kind 1).

Not in this language: none of the water functions.

The Fortran module `ricemath_helmholtz` is a thin layer over the C library. Every function returns a
status: 0 is success, any other value is an error code. On an error the output argument is not changed.

## Mixtures

### reducing_gerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Call:** `status = rmh_reducing_gerg(x, pure, pairs, dt_dx, drho_dx, out)`

**Inputs:** `x` are the mole fractions (they add up to 1); `pure` holds one `rmh_pure_critical` (`t_c` in K, `rho_c` in mol/m³) for each component; `pairs` holds n(n-1)/2 `rmh_gerg_pair` values (`beta_t`, `gamma_t`, `beta_v`, `gamma_v`); `dt_dx` and `drho_dx` have one element for each component.

**Result:** `out` is an `rmh_reducing` with `t_r` in K and `rho_r` in mol/m³. `dt_dx` and `drho_dx` get the derivatives with respect to each mole fraction.

**It fails when:** the fractions do not add up to 1, or a size is wrong (kind 1). The outputs stay unchanged.

### reducing_lj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Call:** `status = rmh_reducing_lj(x, pure, pairs, dt_dx, drho_dx, out)`

**Inputs:** as for `reducing_gerg`, but `pairs` holds `rmh_lj_pair` values (`zeta_t`, `zeta_v`).

**Result:** as for `reducing_gerg`.

**It fails when:** the fractions do not add up to 1, or a size is wrong (kind 1). The outputs stay unchanged.

### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Call:** `status = rmh_departure(x, pairs, delta, tau, dx, out)`

**Inputs:** `x` are the mole fractions (they add up to 1); `pairs` holds n(n-1)/2 `rmh_departure_pair` values, each with the factor `f` and its `power` and `gerg` term lists; `delta` is the reduced density and `tau` the inverse reduced temperature (both without unit); `dx` has one element for each component.

**Result:** `out` is an `rmh_derivs` (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`, no unit). `dx` gets the derivative with respect to each mole fraction. For a pure component all six values are 0.

**It fails when:** the fractions do not add up to 1, `delta` is negative, or a size is wrong (kind 1). The outputs stay unchanged.

Not in this language: `mixture_alpha` and `mixture_alpha_departure` (they need nested lists of components; use the C library).

## Plain usage

```fortran
program plain
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  type(rmh_ancillary_term) :: terms(1)
  real(c_double) :: p
  integer(c_int32_t) :: status
  terms(1) = rmh_ancillary_term(-4.0_c_double, 1.5_c_double)
  status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, 200.0_c_double, p)
  if (status == 0) print *, p   ! the pressure in Pa
end program
```

The coefficients here are made up; they are not a real fluid.

## Optional uncertainty

When the temperature has a standard deviation, give it as an `rmh_measured` value. The same function
name then gives the value, the standard deviation, a gradient and a note. Both calls side by side:

```fortran
type(rmh_measured) :: t
type(rmh_measured_out) :: out
real(c_double) :: p, grad(1)
character(len=:), allocatable :: why

! plain call                                      ! measured call, same name
status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, 200.0_c_double, p)
t = rmh_measured(200.0_c_double, 0.5_c_double)
status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, t, out, gradient=grad, message=why)
```

`out%value` has the bits of the plain value; `out%std_dev` is the standard deviation; `out%note` is 0 or
a note code. `rmh_note_text(out%note)` gives the text of a note (`rmh_note_text_t` adds the input name).
Pass `correlation=` with a table to give correlations (one input here, so the table is 1 x 1).
A negative, infinite or NaN `std_dev` gives a status of kind 7 and `message` names `std_dev`; other
errors keep their plain reason. When the temperature plus or minus two standard deviations leaves the
range, the call still succeeds, the result is complete and the note is near_limit. The procedures
in this module have no jump seams, so no output is unavailable. Plain calls do not change.

## Other functions

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Call:** `rmh_alpha0`; the status comes first, then the result in the output argument.

**Inputs:** `ideal`: coefficients with the shared ideal rules; `delta`: finite reduced density > 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Call:** `rmh_alphar`; the status comes first, then the result in the output argument.

**Inputs:** `res`: coefficients with the shared residual rules; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.

### power_terms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `rmh_power_terms`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### gauss_terms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `rmh_gauss_terms`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### nonanalytic_terms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `rmh_nonanalytic_terms`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`.

### double_exp_terms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `rmh_double_exp_terms`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt`; `delta`: finite reduced density >= 0, without units; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### sinh_cosh_terms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Call:** `rmh_sinh_cosh_terms`; the status comes first, then the result in the output argument.

**Inputs:** `sinh`, `cosh`: lists of coefficients without units, each with finite `v` and finite positive `theta`; `tau`: finite reduced inverse temperature > 0, without units.

**Result:** A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

**It fails when:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`).

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Call:** `rmh_state`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`).

### state_derived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Call:** `rmh_state_derived`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite molar density > 0 mol/m³ (no `rho_max` check here).

**Result:** A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

**It fails when:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`.

### density_pt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Call:** `rmh_density_pt`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units.

**Result:** Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

**It fails when:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through.

### spinodal_densities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Call:** `rmh_spinodal_densities`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through.

### flash_pt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Call:** `rmh_flash_pt`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `t`: finite temperature > 0 K.

**Result:** A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

**It fails when:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors.

### critical_point

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Call:** `rmh_critical_point`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t0`: start temperature > 0 K; `rho0`: start density in mol/m³, above 0 and at most `rho_max`.

**Result:** The critical temperature in K, density in mol/m³, pressure in Pa and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

### saturation_t_from_ancillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Call:** `rmh_saturation_t_from_ancillary`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `liquid`, `vapor`: fit terms; `t`: temperature in K below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), a value is not finite (`NoValue`), or the steps do not converge (`NoConvergence`).

### saturation_t_from_spinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Call:** `rmh_saturation_t_from_spinodal`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: temperature in K, above 0 and below the critical temperature.

**Result:** Saturation pressure in Pa, both densities in mol/m³ and the step count.

**It fails when:** An input is invalid (`InvalidInput`), there is no pressure range between the stability limits (`NoValue`), or a solve does not converge (`NoConvergence`).

### saturation_t

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Call:** `rmh_saturation_t`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

### saturation_p

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Call:** `rmh_saturation_p`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`).

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Call:** `rmh_vaporization`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through.

### saturation_slopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Call:** `rmh_saturation_slopes`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence.

**Result:** A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`.

### flash_ph

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `rmh_flash_ph`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `h`: finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

### flash_ps

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `rmh_flash_ps`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure > 0 Pa; `s`: finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`.

**Result:** A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

**It fails when:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`.

### flash_tq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Call:** `rmh_flash_tq`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature with `0 < t < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

### flash_pq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Call:** `rmh_flash_pq`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `p`: finite pressure with `0 < p < fluid.p_crit`, in Pa; `t0`: finite start temperature with `0 < t0 < fluid.t_crit`, in K; `quality`: finite vapor mole fraction from 0 to 1, without units; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence.

**Result:** A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through.

### flash_trho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Call:** `rmh_flash_trho`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K; `rho`: finite bulk molar density > 0 mol/m³; `rho_l0`: finite liquid start density > 0 mol/m³; `vapor_start`: finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature.

**Result:** A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

**It fails when:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail.

### ancillary_pressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `rmh_ancillary_pressure`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### ancillary_liquid_density

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `rmh_ancillary_liquid_density`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### ancillary_vapor_density

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `rmh_ancillary_vapor_density`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical density > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### ancillary_pressure_dt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Call:** `rmh_ancillary_pressure_dt`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical value > 0 Pa; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in Pa/K.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### ancillary_liquid_density_dt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Call:** `rmh_ancillary_liquid_density_dt`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### ancillary_vapor_density_dt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Call:** `rmh_ancillary_vapor_density_dt`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `rho_crit`: finite critical value > 0 mol/m³; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Temperature slope in mol/(m³ K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### surface_tension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Call:** `rmh_surface_tension`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface tension in N/m; zero at the critical temperature.

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`).

### surface_tension_dt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Call:** `rmh_surface_tension_dt`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; Here `n` is in N/m; `t_crit`: finite critical temperature > 0 K; `t`: finite temperature with `0 < t <= t_crit`, in K.

**Result:** Surface-tension slope in N/(m K).

**It fails when:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.

### ancillary_temperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Call:** `rmh_ancillary_temperature`; the status comes first, then the result in the output argument.

**Inputs:** `terms`: ancillary terms under the shared rules; `t_crit`: finite critical temperature > 0 K; `p_crit`: finite critical pressure > 0 Pa; `t_min`: finite lower bracket temperature with `0 < t_min < t_crit`, in K; `p`: finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval.

**Result:** Estimated temperature in K within `[t_min, t_crit]`.

**It fails when:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`).

### saturation_p_from_ancillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Call:** `rmh_saturation_p_from_ancillary`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules; `t_min`: finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K; `p`: finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts.

**Result:** A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

**It fails when:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`.

### virial_b

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Call:** `rmh_virial_b`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Second virial coefficient in m³/mol; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### virial_c

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Call:** `rmh_virial_c`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Third virial coefficient in m⁶/mol²; either sign is allowed.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### virial_b_dt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Call:** `rmh_virial_b_dt`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Temperature derivative of the second virial coefficient in m³/(mol K).

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### joule_thomson_zero_density

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Call:** `rmh_joule_thomson_zero_density`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t`: finite temperature > 0 K.

**Result:** Limiting Joule-Thomson coefficient in K/Pa.

**It fails when:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through.

### boyle_temperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Call:** `rmh_boyle_temperature`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).

### joule_thomson_inversion_zero_density

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Call:** `rmh_joule_thomson_inversion_zero_density`; the status comes first, then the result in the output argument.

**Inputs:** `fluid`: a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint.

**Result:** A root temperature in K within the bracket; the interval can contain more than one root.

**It fails when:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`).


Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, gerg_terms, mixture_alpha, departure, mixture_alpha_departure, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, ancillary_pressure_u, ancillary_pressure_u_f32, ancillary_pressure_propagate, ancillary_pressure_dt_u, ancillary_pressure_dt_u_f32, ancillary_pressure_dt_propagate, ancillary_liquid_density_u, ancillary_liquid_density_u_f32, ancillary_liquid_density_propagate, ancillary_liquid_density_dt_u, ancillary_liquid_density_dt_u_f32, ancillary_liquid_density_dt_propagate, ancillary_vapor_density_u, ancillary_vapor_density_u_f32, ancillary_vapor_density_propagate, ancillary_vapor_density_dt_u, ancillary_vapor_density_dt_u_f32, ancillary_vapor_density_dt_propagate, surface_tension_u, surface_tension_u_f32, surface_tension_propagate, surface_tension_dt_u, surface_tension_dt_u_f32, surface_tension_dt_propagate, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, Measured::new, Measured::exact, Measured::value, Measured::std_dev, check_correlation, propagate, melting_pressure_u, melting_pressure_u_f32, melting_pressure_propagate, sublimation_pressure_u, sublimation_pressure_u_f32, sublimation_pressure_propagate, water_viscosity_u, water_viscosity_u_f32, water_viscosity_propagate, water_viscosity_enhanced_u, water_viscosity_enhanced_u_f32, water_viscosity_enhanced_propagate, water_conductivity_u, water_conductivity_u_f32, water_conductivity_propagate, water_conductivity_enhanced_u, water_conductivity_enhanced_u_f32, water_conductivity_enhanced_propagate, WaterConductivityCriticalU::new_u

These functions have no Fortran call yet, or are Rust-only helpers: `mixture_alpha` and `mixture_alpha_departure` need nested lists of components, which this module does not have yet.

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

This page adds the water viscosity, water conductivity, melting pressure, melting range and sublimation pressure calls.
The tests of this folder now run in the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
