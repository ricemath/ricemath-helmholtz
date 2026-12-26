# Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

The Ada package `Ricemath_Helmholtz` is a generic library. You choose the float type when you
instantiate a package. The ancillary package gives the boiling-line pressure, the saturated
densities and the surface tension of a fluid that you describe with your own coefficients.

## Plain usage

```ada
with Ricemath_Helmholtz.Ancillary;

procedure Plain is
   package A is new Ricemath_Helmholtz.Ancillary (Long_Float);
   Terms : constant A.Term_Array := [(N => -4.0, T => 1.5)];
   P : constant A.Res.Result := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
begin
   if P.Ok then
      null;  --  P.Value is the pressure in Pa.
   end if;
end Plain;
```

A call gives a `Result`: a value, or an error as a value. You write the literals as they are, with
no qualified expression. The coefficients here are made up; they are not a real fluid.

## Water melting and sublimation

`Ricemath_Helmholtz.Water_Melting` (generic over the float type) has the three functions of
IAPWS R14-08(2011). `Melting_Pressure (Ice, T)` and `Sublimation_Pressure (T)` take `T` in K and
give a pressure in Pa as a `Result`; `Melting_Range (Ice)` gives the record `(Lo, Hi)` in K. A
`T` outside the range, or not finite, gives an invalid-input error that names `t`.

```ada
package W is new Ricemath_Helmholtz.Water_Melting (Long_Float);
--  W.Melting_Pressure (W.Ih, 264.362).Value = 9.85286851558591E+07
--  W.Sublimation_Pressure (250.0).Value     = 7.60126695102464E+01
--  W.Melting_Pressure (W.Ih, 300.0).Ok      = FALSE
```

## Double-exponential terms, spinodal densities and water transport

- `Residual.Double_Exp_Terms (Terms, Dens, Tau)` sums the double-exponential terms and gives the value and six partial derivatives (`Derivs_Result`). It names the first bad term field, then `delta`, then `tau`.
- `Critical.Spinodal_Densities (Fluid, T)` gives `(Vapor, Liquid)` in mol/m^3 for `T` in K. It names `t` for a bad input; `No_Value` or `No_Convergence` when no root is found.
- `Water_Transport` (generic over the float type) has `Water_Viscosity (T, Rho)` in Pa s, `Water_Viscosity_Enhanced (T, Rho, Drho_Dp, Drho_Dp_Ref)`, `Water_Conductivity (T, Rho)` in W/(m K) and `Water_Conductivity_Enhanced (T, Rho, C)` with the record `Conductivity_Critical`. `T` is in K and `Rho` in kg/m^3; a bad field gives an invalid-input error that names it.
- `Ancillary.Ancillary_Temperature (Terms, T_Crit, P_Crit, T_Min, P)` inverts the pressure fit by bisection and gives T in K. Example: `Terms = [(-4.0, 1.0)]`, `T_Crit = 400.0`, `P_Crit = 1.0e6`, `T_Min = 200.0`, `P = 2.63597138115727E+05` gives `3.00000000000000E+02`; `T_Min = 500.0` gives an invalid-input error named `t_min`. A `P` below the fit at `T_Min` gives `No_Value`.
- `Saturation_P_Auto.Saturation_P_From_Ancillary (Fluid, Pressure, Liquid, Vapor, T_Min, P)` (a generic child package over `Saturation_P` and `Ancillary`) finds the start with `Ancillary_Temperature` and the two density fits, then runs `Saturation_P`. It gives the `Saturation_P.Saturation` record.

## Functions

Each function below is in a generic package. You instantiate the package for your float type, as in the examples above. Every call gives a `Result` (or a record with an `Ok` field), with the error as a value. The functions are in the order of the shared page of functions.

### Residual::check

**In plain words:** Checks whether your model for molecular interactions has valid numbers. Use this to catch bad coefficients before a calculation.

**Call:** `F.Check_Residual (R : Residual_Part) return Check_Result` in the generic package `Fluid` (see the instantiation of the generic package for the float type).

**Inputs:** `R`: the residual part of a model.

**Result:** a `Check_Result`: `Ok` is True, or `Failure` holds the first error.

**It fails when:** A term has a field that breaks its rule: an invalid-input error that names the field.

### Fluid::check

**In plain words:** Checks all of the data that you supply for a substance. Use this when you load a new model.

**Call:** `M.Check (M : Fluid_Model) return F.Check_Result` in the generic package `Model` (see the instantiation of the generic package for the float type).

**Inputs:** `M`: a fluid model.

**Result:** a `Check_Result`: `Ok` is True, or `Failure` holds the first error.

**It fails when:** The model has a field that breaks its rule: an invalid-input error that names the field.

### Derivs::zero

**In plain words:** Makes an empty set of energy contributions. Use it as a starting point when you add model terms.

**Call:** `F.Zero : constant Derivs` in the generic package `Fluid` (see the instantiation of the generic package for the float type).

**Inputs:** none.

**Result:** the constant `Derivs` with every entry 0.0.

**It fails when:** It does not fail.

### Derivs::plus

**In plain words:** Combines two contributions to energy and its rates of change. Use it when both contributions describe the same conditions.

**Call:** `F.Plus (X, Y : Derivs) return Derivs` in the generic package `Fluid` (see the instantiation of the generic package for the float type).

**Inputs:** `X`, `Y`: two `Derivs` values.

**Result:** the sum of the two, entry by entry.

**It fails when:** It does not check the entries. Use `F.Finite` to check the sum.

### alpha0

**In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

**Call:** `I.Alpha0 (A1, A2, C : Real; ...; Tau : Real) return Derivs_Result` in the generic package `Ideal` (see the instantiation of the generic package for the float type).

**Inputs:** The ideal-gas coefficients `A1`, `A2`, `C` and the term arrays of the model; `Dens`: reduced density, finite, > 0; `Tau`: reduced inverse temperature, finite, > 0. Both are without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### alphar

**In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

**Call:** `R.Alphar (Res : F.Residual_Part; Dens, Tau : Real) return F.Derivs_Result` in the generic package `Residual` (see the instantiation of the generic package for the float type).

**Inputs:** `Res`: the residual part of the model; `Dens`, `Tau`: reduced density and reduced inverse temperature, finite, > 0, without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### power_terms

**In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `R.Power_Terms (Terms : F.Power_Access; Dens, Tau : Real) return F.Derivs_Result` in the generic package `Residual` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the term list (an access value; null means no terms); `Dens`: reduced density, finite, > 0; `Tau`: reduced inverse temperature, finite, > 0. Both are without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### gauss_terms

**In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `R.Gauss_Terms (Terms : F.Gauss_Access; Dens, Tau : Real) return F.Derivs_Result` in the generic package `Residual` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the term list (an access value; null means no terms); `Dens`: reduced density, finite, > 0; `Tau`: reduced inverse temperature, finite, > 0. Both are without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### nonanalytic_terms

**In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `R.Nonanalytic_Terms (Terms : F.Nonanalytic_Access; Dens, Tau : Real) return F.Derivs_Result` in the generic package `Residual` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the term list (an access value; null means no terms); `Dens`: reduced density, finite, > 0; `Tau`: reduced inverse temperature, finite, > 0. Both are without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### double_exp_terms

**In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

**Call:** `R.Double_Exp_Terms (Terms : Double_Exp_Array; Dens, Tau : Real) return F.Derivs_Result` in the generic package `Residual` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the double-exponential terms; `Dens`, `Tau`: reduced density and reduced inverse temperature, finite, > 0, without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units. It names the first bad term field, then `delta`, then `tau`.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### reducing_gerg

**In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

**Call:** `M.Reducing_Gerg (X, Pure, Pairs, Dt_Dx, Drho_Dx, Value, Status)` in the generic package `Mixture` (see the instantiation of the generic package for the float type).

**Inputs:** `X`: the mole fractions (finite, each from 0 to 1); `Pure`: the critical values of the components; `Pairs`: the GERG pair values. `Dt_Dx` and `Drho_Dx` have the length of `X`.

**Result:** `Value` (a `Reducing` record: reducing temperature in K and reducing density in mol/m^3) and the two slope arrays.

**It fails when:** `Status.Ok` is False and `Status.Failure` holds the first error. The content of the output arrays is not defined then.

### reducing_lj

**In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

**Call:** `M.Reducing_Lj (X, Pure, Pairs, Dt_Dx, Drho_Dx, Value, Status)` in the generic package `Mixture` (see the instantiation of the generic package for the float type).

**Inputs:** `X`: the mole fractions (finite, each from 0 to 1); `Pure`: the critical values of the components; `Pairs`: the Lennard-Jones pair values. `Dt_Dx` and `Drho_Dx` have the length of `X`.

**Result:** `Value` (a `Reducing` record: reducing temperature in K and reducing density in mol/m^3) and the two slope arrays.

**It fails when:** `Status.Ok` is False and `Status.Failure` holds the first error. The content of the output arrays is not defined then.

### mixture_alpha

**In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

**Call:** `M.Mixture_Alpha (X, ..., Status)` in the generic package `Mixture` (see the instantiation of the generic package for the float type).

**Inputs:** `X`: the mole fractions (finite, each from 0 to 1); the components (`Component_Array`), the reducing values, `T` in K and `Rho` in mol/m^3, both finite, > 0.

**Result:** an `Alpha` record: the ideal and residual `Derivs` of the mixture.

**It fails when:** `Status.Ok` is False and `Status.Failure` holds the first error. The content of the output arrays is not defined then.

### departure

**In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

**Call:** `M.Departure (X, ..., Status)` in the generic package `Mixture` (see the instantiation of the generic package for the float type).

**Inputs:** `X`: the mole fractions (finite, each from 0 to 1); the pair terms (`Departure_Array`), `Dens` and `Tau` without units, finite, > 0.

**Result:** the departure `Derivs` of the mixture.

**It fails when:** `Status.Ok` is False and `Status.Failure` holds the first error. The content of the output arrays is not defined then.

### mixture_alpha_departure

**In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

**Call:** `M.Mixture_Alpha_Departure (X, ..., Status)` in the generic package `Mixture` (see the instantiation of the generic package for the float type).

**Inputs:** `X`: the mole fractions (finite, each from 0 to 1); the components, the departure pairs, `T` in K and `Rho` in mol/m^3, finite, > 0.

**Result:** an `Alpha` record that includes the departure part.

**It fails when:** `Status.Ok` is False and `Status.Failure` holds the first error. The content of the output arrays is not defined then.

### sinh_cosh_terms

**In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

**Call:** `I.Sinh_Cosh_Terms (Sinh, Cosh : Planck_Array; Tau : Real) return Derivs_Result` in the generic package `Ideal` (see the instantiation of the generic package for the float type).

**Inputs:** `Sinh`, `Cosh`: the term arrays; `Tau`: reduced inverse temperature, finite, > 0, without units.

**Result:** a `Derivs_Result`: the value and its five partial derivatives, all without units.

**It fails when:** An input that is not finite or breaks its rule gives an invalid-input error that names the field. A value that is not finite gives `No_Value`.

### state

**In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

**Call:** `S.State_At (Fluid : M.Fluid_Model; T, Rho : Real) return State_Result` in the generic package `State` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K and `Rho` in mol/m^3, finite, > 0.

**Result:** a `State_Result`: pressure in Pa and the other properties of the state. `To_Array` gives the 13 values as an array.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### state_derived

**In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

**Call:** `S.State_Derived (Fluid : M.Fluid_Model; T, Rho : Real) return Derived_Result` in the generic package `State` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K and `Rho` in mol/m^3, finite, > 0.

**Result:** a `Derived_Result`: the derived properties, such as the speed of sound and the heat capacities.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### State::to_array

**In plain words:** Puts a set of state properties into a fixed list. Use it to pass results to code that reads values in order.

**Call:** `S.To_Array (V : State_Values) return State_Array` in the generic package `State` (see the instantiation of the generic package for the float type).

**Inputs:** `V`: the thirteen state values.

**Result:** a `State_Array` (index 0 to 12): `P` first and `Ln_Phi` last.

**It fails when:** It does not fail: it does no check and no arithmetic.

### density_pt

**In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

**Call:** `D.Density_Pt (Fluid : M.Fluid_Model; P, T : Real; Phase : Root_Phase) return Res.Result` in the generic package `Density` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa and `T` in K, finite, > 0; `Phase`: `Root_Liquid`, `Root_Vapor` or `Root_Stable`.

**Result:** a `Result` with the density in mol/m^3.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### spinodal_densities

**In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

**Call:** `C.Spinodal_Densities (Fluid : M.Fluid_Model; T : Real) return Spinodal_Result` in the generic package `Critical` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** the record `(Vapor, Liquid)` in mol/m^3.

**It fails when:** A bad `T` gives an invalid-input error that names `t`. `No_Value` or `No_Convergence` when no root is found.

### flash_pt

**In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

**Call:** `FL.Flash_Pt (Fluid : M.Fluid_Model; P, T : Real) return Pt_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa and `T` in K, finite, > 0.

**Result:** a `Pt_Result`: the phase and the state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### critical_point

**In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

**Call:** `C.Critical_Point (Fluid : M.Fluid_Model; T0, Rho0 : Real) return Critical_Result` in the generic package `Critical` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T0` in K and `Rho0` in mol/m^3: the start point, finite, > 0.

**Result:** a `Critical_Result` with the critical temperature in K, the density in mol/m^3 and the pressure in Pa.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### saturation_t_from_ancillary

**In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

**Call:** `C.Saturation_T_From_Ancillary (Fluid : M.Fluid_Model; Liquid, Vapor : A.Term_Array; T : Real) return SA.Saturation_Result` in the generic package `Critical` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `Liquid`, `Vapor`: the two density fits; `T` in K.

**Result:** a `Saturation_Result` (as for `Saturation_T`).

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### saturation_t_from_spinodal

**In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

**Call:** `C.Saturation_T_From_Spinodal (Fluid : M.Fluid_Model; T : Real) return SA.Saturation_Result` in the generic package `Critical` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** a `Saturation_Result` (as for `Saturation_T`).

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### saturation_t

**In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

**Call:** `SA.Saturation_T (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real) return Saturation_Result` in the generic package `Saturation` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K; `Rho_L0`: the start liquid density and `Vapor_Start`: the start vapor value, in mol/m^3.

**Result:** a `Saturation_Result`: the pressure in Pa and the two saturated densities in mol/m^3.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### saturation_p

**In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

**Call:** `SP.Saturation_P (Fluid : M.Fluid_Model; P, T0, Rho_L0, Rho_V0 : Real) return Saturation` in the generic package `Saturation_P` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa; `T0` in K, `Rho_L0` and `Rho_V0` in mol/m^3: the start values.

**Result:** a `Saturation` record: the temperature in K and the two densities.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### vaporization

**In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

**Call:** `SA.Vaporization (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real) return Vaporization_Result` in the generic package `Saturation` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K; `Rho_L0`: the start liquid density and `Vapor_Start`: the start vapor value, in mol/m^3.

**Result:** a `Vaporization_Result`: the saturation values and the heat of vaporization in J/mol.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### saturation_slopes

**In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

**Call:** `SA.Saturation_Slopes (Fluid : M.Fluid_Model; T, Liquid0, Vapor0 : Real) return Slopes_Result` in the generic package `Saturation` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K; `Liquid0`, `Vapor0`: the saturated densities in mol/m^3.

**Result:** a `Slopes_Result`: the slopes of the saturation line.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### flash_ph

**In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `FL.Flash_Ph (Fluid : M.Fluid_Model; P, H, T_Lo, T_Hi : Real) return Px_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa, finite, > 0; `H` in J/mol; `T_Lo`, `T_Hi` in K: the search range, `T_Lo` < `T_Hi`.

**Result:** a `Px_Result`: the temperature in K, the phase and the state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### flash_ps

**In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

**Call:** `FL.Flash_Ps (Fluid : M.Fluid_Model; P, S, T_Lo, T_Hi : Real) return Px_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa, finite, > 0; `S` in J/(mol K); `T_Lo`, `T_Hi` in K: the search range, `T_Lo` < `T_Hi`.

**Result:** a `Px_Result`: the temperature in K, the phase and the state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### flash_tq

**In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

**Call:** `FL.Flash_Tq (Fluid : M.Fluid_Model; T, Quality, Rho_L0, Vapor_Start : Real) return Quality_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K; `Quality`: the vapor fraction, from 0 to 1; `Rho_L0`: the start liquid density and `Vapor_Start`: the start vapor value, both in mol/m^3.

**Result:** a `Quality_Result`: the saturation state and the mixed state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### flash_pq

**In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

**Call:** `FL.Flash_Pq (Fluid : M.Fluid_Model; P, Quality, T0, Rho_L0, Vapor_Start : Real) return Quality_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `P` in Pa; `Quality`: the vapor fraction, from 0 to 1; `T0` in K, `Rho_L0` and `Vapor_Start` in mol/m^3: the start values.

**Result:** a `Quality_Result`: the saturation state and the mixed state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### flash_trho

**In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

**Call:** `FL.Flash_Trho (Fluid : M.Fluid_Model; T, Rho, Rho_L0, Vapor_Start : Real) return Density_Result` in the generic package `Flash` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K; `Rho` in mol/m^3; `Rho_L0` and `Vapor_Start` in mol/m^3: the start values.

**Result:** a `Density_Result`: the phase and the state.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### ancillary_pressure

**In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `A.Ancillary_Pressure (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `P_Crit` in Pa; `T` in K, finite, > 0.

**Result:** a `Result` with the value in Pa.

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_liquid_density

**In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `A.Ancillary_Liquid_Density (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `Rho_Crit` in mol; `T` in K, finite, > 0.

**Result:** a `Result` with the value in mol/m^3.

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_vapor_density

**In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

**Call:** `A.Ancillary_Vapor_Density (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `Rho_Crit` in mol; `T` in K, finite, > 0.

**Result:** a `Result` with the value in mol/m^3.

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_pressure_dt

**In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

**Call:** `A.Ancillary_Pressure_Dt (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `P_Crit` in Pa; `T` in K, finite, > 0.

**Result:** a `Result` with the value in Pa/K.

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_liquid_density_dt

**In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

**Call:** `A.Ancillary_Liquid_Density_Dt (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `Rho_Crit` in mol; `T` in K, finite, > 0.

**Result:** a `Result` with the value in mol/(m^3 K).

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_vapor_density_dt

**In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

**Call:** `A.Ancillary_Vapor_Density_Dt (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `Rho_Crit` in mol; `T` in K, finite, > 0.

**Result:** a `Result` with the value in mol/(m^3 K).

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### surface_tension

**In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

**Call:** `A.Surface_Tension (Terms : Term_Array; T_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `T` in K, finite, > 0.

**Result:** a `Result` with the value in N/m.

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### surface_tension_dt

**In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

**Call:** `A.Surface_Tension_Dt (Terms : Term_Array; T_Crit, T : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `T` in K, finite, > 0.

**Result:** a `Result` with the value in N/(m K).

**It fails when:** A bad field or a `T` outside the range gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### ancillary_temperature

**In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

**Call:** `A.Ancillary_Temperature (Terms : Term_Array; T_Crit, P_Crit, T_Min, P : Real) return Res.Result` in the generic package `Ancillary` (see the instantiation of the generic package for the float type).

**Inputs:** `Terms`: the fit terms; `T_Crit` in K; `P_Crit` in Pa; `T_Min` in K, below `T_Crit`; `P` in Pa.

**Result:** a `Result` with the temperature in K.

**It fails when:** `T_Min` outside the range gives an invalid-input error named `t_min`. A `P` below the fit at `T_Min` gives `No_Value`.

### saturation_p_from_ancillary

**In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

**Call:** `SPA.Saturation_P_From_Ancillary (Fluid : M.Fluid_Model; Pressure, Liquid, Vapor, T_Min, P : Real) return SP.Saturation` in the generic package `Saturation_P_Auto` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `Pressure`, `Liquid`, `Vapor`: the three ancillary fits; `T_Min` in K; `P` in Pa.

**Result:** a `Saturation_P.Saturation` record.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### virial_b

**In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

**Call:** `V.Virial_B (Fluid : M.Fluid_Model; T : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** a `Result` with the value; the units are the units of the fluid model.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### virial_c

**In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

**Call:** `V.Virial_C (Fluid : M.Fluid_Model; T : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** a `Result` with the value; the units are the units of the fluid model.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### virial_b_dt

**In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

**Call:** `V.Virial_B_Dt (Fluid : M.Fluid_Model; T : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** a `Result` with the value; the units are the units of the fluid model.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### joule_thomson_zero_density

**In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

**Call:** `V.Joule_Thomson_Zero_Density (Fluid : M.Fluid_Model; T : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T` in K, finite, > 0.

**Result:** a `Result` with the value; the units are the units of the fluid model.

**It fails when:** A bad input gives an invalid-input error that names it; a result that is not finite gives `No_Value`.

### boyle_temperature

**In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

**Call:** `V.Boyle_Temperature (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T_Lo`, `T_Hi` in K: the search range, 0 < `T_Lo` < `T_Hi`.

**Result:** a `Result` with the temperature in K.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.

### joule_thomson_inversion_zero_density

**In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

**Call:** `V.Joule_Thomson_Inversion_Zero_Density (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result` in the generic package `Virial` (see the instantiation of the generic package for the float type).

**Inputs:** `Fluid`: the fluid model; `T_Lo`, `T_Hi` in K: the search range, 0 < `T_Lo` < `T_Hi`.

**Result:** a `Result` with the temperature in K.

**It fails when:** A bad input gives an invalid-input error that names it. A root that is not found gives `No_Value`; a solver that does not converge gives `No_Convergence`.


Not in this language: Ideal::check, Derivs::to_array, gerg_terms, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite

## Optional uncertainty

The eight ancillary functions, `Melting_Pressure` and `Sublimation_Pressure` have a measured form. The uncertain forms of the water transport functions (`Water_Viscosity`, `Water_Viscosity_Enhanced`, `Water_Conductivity`, `Water_Conductivity_Enhanced`), and of the double-exponential, spinodal and ancillary inverse functions, are not in Ada yet.

When a temperature has a standard deviation, give it as a `Measured` value. The same function
name then gives the value, the standard deviation, the gradient and a note. Both calls side by side:

```ada
M : constant A.Meas.Measured := (Value => 200.0, Std_Dev => 0.5);

P : constant A.Res.Result  := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
U : constant A.Meas.Uncertain := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, M);
```

`U.Value` has the same bits as `P.Value`. `U.Std_Dev` is the standard deviation and `U.Gradient`
is the slope with respect to the temperature. An exact input has `Std_Dev => 0.0` (or use
`A.Meas.Exact`).

Note access: `A.Meas.Image (U.Info)` gives the text of the note. It is empty for no note and
`near_limit: t` when the temperature plus or minus 2 standard deviations leaves its range. The
call still gives the full result. `A.Meas.Value_Of (U)` raises `Unavailable_Output` when a note
says that the output is unavailable. A standard deviation that is negative, infinite or NaN gives
an error that names `std_dev`; other errors keep their plain reason.

The melting and sublimation functions work the same way (`W` is `Water_Melting` for the float type):

```ada
Plain : constant W.Res.Result    := W.Melting_Pressure (W.Ih, 260.0);
Meas  : constant W.Meas.Uncertain :=
  W.Melting_Pressure (W.Ih, (Value => 260.0, Std_Dev => 0.5));
```

`Meas.Value` has the bits of `Plain.Value`. The ice form stays a plain argument, so no corner of two
melting curves lies inside one call. The note is `near_limit: t` when the temperature plus or minus
2 standard deviations leaves the range of the ice form (or 50 K to 273.16 K for the sublimation).

Plain calls do not change: their types, errors, result bits, dependencies and speed stay the same.

## Release notes

### 0.1.2 — Ada 2026-12-25

- Each function that the Ada package has now has a section in plain words with its call, its inputs, its result and its errors. The functions that Ada does not have are on one line.
- No change to the functions or their results.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
