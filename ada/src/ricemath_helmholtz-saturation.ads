--  The saturation state at a given temperature, from src/saturation.rs.
--  T in K, densities in mol/m^3, P in Pa.
--  Errors, in this order: the fluid, t (finite, > 0, < t_crit), rho_l0
--  (finite, > 0), rho_v0 (finite, > 0, < rho_l0).

with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.State;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
   with package S is new Ricemath_Helmholtz.State (Real, F, I, M, R);
package Ricemath_Helmholtz.Saturation with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  Iterations is the Newton step count, 1 to 100.
   type Saturation_Values is record
      P, Rho_L, Rho_V : Real;
      Iterations      : Positive;
   end record;

   type Saturation_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Saturation_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Newton on the reduced densities for equal pressure and equal Gibbs
   --  energy (Akasaka 2008): J = delta (1 + x1), K = x1 + alphar + ln delta,
   --  x1 = delta alphar_d. p = rho_v R t (1 + x1 at the vapor density).
   --  Errors: No_Value for a residual or an output that is not finite;
   --  No_Convergence for bad Newton densities, the trivial solution
   --  (delta_l - delta_v <= 2^-20 delta_l) or more than 100 steps.
   function Saturation_T
     (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real)
      return Saturation_Result;

   type Vaporization_Values is record
      Sat        : Saturation_Values;
      Dh, Ds     : Real;  --  J/mol and J/(mol K)
      Dp_Dt      : Real;  --  Pa/K
   end record;

   type Vaporization_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Vaporization_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  dh = h_v - h_l, ds = s_v - s_l, dp_dt = dh / (t (1/rho_v - 1/rho_l)).
   --  Errors: those of Saturation_T and S.State_At; No_Value when an output
   --  is not finite.
   function Vaporization
     (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real)
      return Vaporization_Result;

   --  Slopes along the saturation line: densities in mol/(m^3 K), enthalpies
   --  and the saturated heat capacities c_sat = t ds/dT in J/(mol K).
   type Slopes_Values is record
      Vap                    : Vaporization_Values;
      Drho_L_Dt, Drho_V_Dt   : Real;
      Dh_L_Dt, Dh_V_Dt       : Real;
      C_Sat_L, C_Sat_V       : Real;
   end record;

   type Slopes_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Slopes_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  With D = dp_dt of Vaporization and the state at each phase density:
   --  drho/dT = (D - dp_dt) / dp_drho,
   --  dh/dT = cv + dp_dt / rho + (dp_drho / rho - t dp_dt / rho^2) drho/dT,
   --  c_sat = cv - t dp_dt / rho^2 drho/dT.
   --  Errors: those of Vaporization and S.State_At; No_Value when not finite.
   function Saturation_Slopes
     (Fluid : M.Fluid_Model; T, Liquid0, Vapor0 : Real) return Slopes_Result;

end Ricemath_Helmholtz.Saturation;
