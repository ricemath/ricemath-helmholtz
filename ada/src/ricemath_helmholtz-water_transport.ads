--  Shear viscosity (IAPWS R12-08) and thermal conductivity (IAPWS R15-11)
--  of ordinary water, from src/water_viscosity.rs and
--  src/water_conductivity.rs. T in K, Rho is a mass density in kg/m^3,
--  viscosity in Pa s, conductivity in W/(m K). The caller checks the
--  pressure and phase limits of the releases.
--  Errors: Invalid_Input names the first bad field, in the order of the
--  parameters (t finite > 0; rho and the derivatives finite >= 0; in the
--  critical record cp, cv, viscosity > 0 and cv <= cp). No_Value when a
--  result is not finite and positive. The correlation length of the
--  enhanced calls is computed in Long_Float.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Water_Transport with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   package Res is new Ricemath_Helmholtz.Results (Real);

   --  Viscosity without the critical enhancement.
   function Water_Viscosity (T, Rho : Real) return Res.Result;

   --  Drho_Dp is the derivative of the density with respect to the
   --  pressure at the state; Drho_Dp_Ref the same at 970.644 K at the
   --  same density (both in kg/m^3 per Pa).
   function Water_Viscosity_Enhanced
     (T, Rho, Drho_Dp, Drho_Dp_Ref : Real) return Res.Result;

   --  The five EOS and viscosity values of the enhanced conductivity.
   type Conductivity_Critical is record
      Cp, Cv      : Real;
      Viscosity   : Real;
      Drho_Dp     : Real;
      Drho_Dp_Ref : Real;
   end record;

   --  Conductivity without the critical enhancement.
   function Water_Conductivity (T, Rho : Real) return Res.Result;

   function Water_Conductivity_Enhanced
     (T, Rho : Real; Critical : Conductivity_Critical) return Res.Result;

end Ricemath_Helmholtz.Water_Transport;
