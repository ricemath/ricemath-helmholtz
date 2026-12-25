--  Critical point and saturation at T with automatic starts, from
--  src/critical.rs. T in K, densities in mol/m^3, P in Pa.
--  critical_point errors, in this order: the fluid, t0 (finite, > 0),
--  rho0 (finite, > 0, <= rho_max).
--  saturation_t_from_spinodal errors, in this order: the fluid, then t
--  (finite, > 0, < t_crit).
--  saturation_t_from_ancillary errors: the liquid fit, the vapor fit,
--  then Saturation_T.

with Ricemath_Helmholtz.Ancillary;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Saturation;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
   with package A is new Ricemath_Helmholtz.Ancillary (Real);
   with package SA is new
     Ricemath_Helmholtz.Saturation (Real, F, I, M, others => <>);
package Ricemath_Helmholtz.Critical with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  Iterations is the Newton step count, 1 to 100.
   type Critical_Values is record
      T, Rho, P  : Real;
      Iterations : Positive;
   end record;

   type Critical_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Critical_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The point where dp/drho and d2p/drho2 are both zero, from a start
   --  (T0, Rho0) near that point. Newton on (delta, tau). The third
   --  derivative and the Jacobian are finite differences.
   --  Errors: No_Value when the critical pressure is not finite;
   --  No_Convergence when a step is not finite, the density leaves the
   --  range, or 100 steps are not enough. A model can have more than one
   --  solution; non-analytic terms can fail at delta = 1 or tau = 1.
   function Critical_Point
     (Fluid : M.Fluid_Model; T0, Rho0 : Real) return Critical_Result;

   --  The least (Vapor) and greatest (Liquid) spinodal densities in
   --  mol/m^3 at T in K, from src/density.rs spinodal_densities.
   type Spinodal_Values is record
      Vapor, Liquid : Real;
   end record;

   type Spinodal_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Spinodal_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Errors, in this order: the fluid, then t (finite, > 0); No_Value when
   --  a root is not bracketed or a value is not finite; No_Convergence when
   --  a bisection exceeds 200 steps. Any t is accepted, also t >= t_crit.
   function Spinodal_Densities
     (Fluid : M.Fluid_Model; T : Real) return Spinodal_Result;

   --  Saturation_T with start densities from two caller ancillary fits.
   --  The fits use Fluid.T_Crit and Fluid.Rho_Crit.
   function Saturation_T_From_Ancillary
     (Fluid : M.Fluid_Model; Liquid, Vapor : A.Term_Array; T : Real)
      return SA.Saturation_Result;

   --  Saturation at T with no caller start: the Maxwell construction
   --  between the two spinodal densities, then Saturation_T.
   --  Errors: No_Value when the spinodals give no pressure interval;
   --  No_Convergence when a bisection exceeds 200 steps; other errors
   --  come from the residual and from Saturation_T.
   function Saturation_T_From_Spinodal
     (Fluid : M.Fluid_Model; T : Real) return SA.Saturation_Result;

end Ricemath_Helmholtz.Critical;
