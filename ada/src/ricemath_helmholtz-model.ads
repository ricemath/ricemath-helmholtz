--  The Fluid record of src/fluid.rs for a solver, and Fluid.check.
--  Errors, in this order: the eight scalars (finite, > 0), rho_max > rho_crit,
--  the ideal part (a1, a2, c, each power n and t, each Planck v and theta),
--  then the residual terms.

with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
package Ricemath_Helmholtz.Model with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   type Ideal_Power_Access is access constant I.Power_Array;
   type Ideal_Planck_Access is access constant I.Planck_Array;

   --  Units: K, mol/m^3, J/(mol K), kg/mol, Pa. A null access is an empty list.
   type Fluid_Model is record
      T_Red, Rho_Red, R, Molar_Mass : Real;
      T_Crit, P_Crit, Rho_Crit      : Real;
      Rho_Max                       : Real;
      A1, A2, C                     : Real;
      Ideal_Power                   : Ideal_Power_Access;
      Ideal_Planck                  : Ideal_Planck_Access;
      Residual                      : F.Residual_Part;
   end record;

   --  Ok is True, or Failure holds the first error.
   function Check (M : Fluid_Model) return F.Check_Result;

end Ricemath_Helmholtz.Model;
