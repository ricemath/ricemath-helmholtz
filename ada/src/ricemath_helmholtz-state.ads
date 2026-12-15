--  The state from (T, rho) of src/state.rs. T in K, rho in mol/m^3, energies
--  in J/mol, S, Cv, Cp in J/(mol K), W in m/s, Dp_Drho in Pa m^3/mol,
--  Dp_Dt in Pa/K.
--  Errors, in this order: the fluid, then t and rho (finite, > 0).

with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
package Ricemath_Helmholtz.State with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  The fields of the Rust State, in the order of its to_array.
   type State_Values is record
      P, Z, U, H, S, A, G, Cv, Cp, W, Dp_Drho, Dp_Dt, Ln_Phi : Real;
   end record;

   type State_Array is array (0 .. 12) of Real;

   --  The thirteen fields, p first and ln_phi last. No check, no arithmetic.
   function To_Array (V : State_Values) return State_Array;

   type State_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : State_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The Rust function state. With i = alpha0, r = alphar, x1 = delta r.a_d,
   --  dpr = 1 + 2 x1 + delta^2 r.a_dd and z = 1 + x1: p = rho R T z,
   --  u = R T tau a_t, h = R T (z + tau a_t), s = R (tau a_t - a),
   --  a = R T a, g = R T (a + z), cv = -R tau^2 a_tt,
   --  cp = cv + R y^2 / dpr, w = sqrt (R T / M (dpr - y^2 / ctt)),
   --  ln_phi = r.a + x1 - ln_1p (x1).
   --  Errors: No_Value for dpr <= 0, z <= 0, w^2 <= 0, a derivative or a
   --  field that is not finite. The name State_At avoids the package name.
   function State_At
     (Fluid : M.Fluid_Model; T, Rho : Real) return State_Result;

   type Derived_Values is record
      Kappa_T, Alpha_P, Mu_Jt, Kappa_S, Gamma, Kappa_Isentropic : Real;
   end record;

   type Derived_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Derived_Values;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The Rust state_derived: kappa_t = 1 / (rho dp_drho) in 1/Pa,
   --  alpha_p = dp_dt / (rho dp_drho) in 1/K, mu_jt in K/Pa, kappa_s in 1/Pa,
   --  gamma = cp / cv, kappa_isentropic = rho M w^2 / p.
   --  Errors: those of State_At, or No_Value for a field that is not finite.
   function State_Derived
     (Fluid : M.Fluid_Model; T, Rho : Real) return Derived_Result;

end Ricemath_Helmholtz.State;
