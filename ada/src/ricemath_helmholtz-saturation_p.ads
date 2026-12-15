--  The saturation state at a given pressure, from src/saturation_p.rs: the
--  saturation temperature and the two densities. P in Pa, T in K, densities
--  in mol/m^3.
--  Errors, in this order: the fluid, p (finite, > 0, < p_crit), t0 (finite,
--  > 0, < t_crit), rho_l0 (finite, > 0), rho_v0 (finite, > 0, < rho_l0).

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
package Ricemath_Helmholtz.Saturation_P with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  T in K, Rho_L and Rho_V in mol/m^3, Iterations from 1 to 100.
   type Saturation (Ok : Boolean := False) is record
      case Ok is
         when True =>
            T, Rho_L, Rho_V : Real;
            Iterations      : Positive;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Newton on (T, rho_l, rho_v) for p_l = p_v = p and K_l = K_v, with
   --  K = delta alphar_d + alphar + ln (delta), a 3 x 3 solve by Cramer's
   --  rule and step halving (30 halvings, 100 steps at most).
   --  Errors: No_Value for a residual that is not finite;
   --  No_Convergence when halving or the 100 steps run out.
   function Saturation_P
     (Fluid : M.Fluid_Model; P, T0, Rho_L0, Rho_V0 : Real) return Saturation;

end Ricemath_Helmholtz.Saturation_P;
