--  The flash functions of src/flash.rs. P in Pa, T in K, rho in mol/m^3,
--  h, u in J/mol, s in J/(mol K), quality in 0 .. 1 (molar vapor fraction).
--  Errors, in this order: the fluid, then the inputs in argument order
--  (p, t, quality and the start values as each function states).

with Ricemath_Helmholtz.Density;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Saturation;
with Ricemath_Helmholtz.Saturation_P;
with Ricemath_Helmholtz.State;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package D is new
     Ricemath_Helmholtz.Density (Real, F, I, M, others => <>);
   with package SP is new
     Ricemath_Helmholtz.Saturation_P (Real, F, I, M, others => <>);
   with package ST is new
     Ricemath_Helmholtz.State (Real, F, I, M, others => <>);
   with package SA is new
     Ricemath_Helmholtz.Saturation (Real, F, I, M, others => <>);
package Ricemath_Helmholtz.Flash with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   type Pt_Values is record
      Phase : Flash_Phase;
      Rho   : Real;
      State : ST.State_Values;
   end record;

   type Pt_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pt_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Rho = density_pt (p, t, Stable), then the state at (t, rho). Phase:
   --  supercritical when t > t_crit and p > p_crit, else liquid when
   --  rho > rho_crit, else vapor.
   --  Errors: p, then t (finite, > 0); those of Density_Pt and State_At.
   function Flash_Pt (Fluid : M.Fluid_Model; P, T : Real) return Pt_Result;

   --  Has_Quality is False for a single phase (the Rust None).
   type Px_Values is record
      T, Rho      : Real;
      Has_Quality : Boolean;
      Quality     : Real;
   end record;

   type Px_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Px_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The temperature in [t_lo, t_hi] where the molar enthalpy is H at
   --  pressure P: first on the coexistence line, then by bisection (200
   --  steps at most). H in J/mol.
   --  Errors: p (> 0), h (finite), t_lo (> 0), t_hi (finite, > t_lo);
   --  No_Value without a sign change; No_Convergence after 200 steps.
   function Flash_Ph
     (Fluid : M.Fluid_Model; P, H, T_Lo, T_Hi : Real) return Px_Result;

   --  The same for the molar entropy S in J/(mol K). Error name: s.
   function Flash_Ps
     (Fluid : M.Fluid_Model; P, S, T_Lo, T_Hi : Real) return Px_Result;

   type Quality_Values is record
      T, P, Rho_L, Rho_V, Rho, U, H, S : Real;
   end record;

   type Quality_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Quality_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Saturation at t, then the mixture: 1 / rho = (1 - q) / rho_l + q /
   --  rho_v and x = x_l + q (x_v - x_l) for u, h and s.
   --  Errors: t (> 0), quality (finite, 0 .. 1); those of Saturation_T.
   function Flash_Tq
     (Fluid : M.Fluid_Model; T, Quality, Rho_L0, Vapor_Start : Real)
      return Quality_Result;

   --  The same from the pressure; T0 starts the saturation solve.
   --  Errors: p (> 0), quality; those of Saturation_P.
   function Flash_Pq
     (Fluid                           : M.Fluid_Model;
      P, Quality, T0, Rho_L0, Vapor_Start : Real) return Quality_Result;

   --  Two_Phase is False for a single phase: Single holds its state.
   type Density_Values (Two_Phase : Boolean := False) is record
      case Two_Phase is
         when False =>
            Single : ST.State_Values;

         when True =>
            Quality : Real;
            Flash   : Quality_Values;
      end case;
   end record;

   type Density_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Density_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  A single phase at t >= t_crit or outside (rho_v, rho_l), else the
   --  mixture of quality (1/rho - 1/rho_l) / (1/rho_v - 1/rho_l).
   --  Errors: t, rho, rho_l0, rho_v0 (> 0), rho_v0 < rho_l0.
   function Flash_Trho
     (Fluid : M.Fluid_Model; T, Rho, Rho_L0, Vapor_Start : Real)
      return Density_Result;

end Ricemath_Helmholtz.Flash;
