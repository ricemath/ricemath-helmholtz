--  Saturation at a given pressure with starts from three caller ancillary
--  fits, from saturation_p_from_ancillary in src/saturation_p.rs. P in Pa,
--  T_Min in K. The fits use Fluid.T_Crit, Fluid.P_Crit and Fluid.Rho_Crit.

with Ricemath_Helmholtz.Ancillary;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Saturation_P;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
   with package A is new Ricemath_Helmholtz.Ancillary (Real);
   with package SP is new
     Ricemath_Helmholtz.Saturation_P (Real, F, I, M, others => <>);
package Ricemath_Helmholtz.Saturation_P_Auto with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   --  T0 = Ancillary_Temperature (Pressure, T_Min, P), the two density fits
   --  at T0, then Saturation_P (Fluid, P, T0, Rho_L0, Rho_V0). Errors are
   --  those of the three steps, in that order.
   function Saturation_P_From_Ancillary
     (Fluid                    : M.Fluid_Model;
      Pressure, Liquid, Vapor  : A.Term_Array;
      T_Min, P                 : Real) return SP.Saturation;

end Ricemath_Helmholtz.Saturation_P_Auto;
