--  The virial coefficients of src/virial.rs. T in K. B in m^3/mol, C in
--  m^6/mol^2, dB/dT in m^3/(mol K), mu_jt in K/Pa.
--  Errors, in this order: the fluid, then t (finite, > 0); for the two
--  interval functions t_lo (finite, > 0), then t_hi (finite, > t_lo).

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
package Ricemath_Helmholtz.Virial with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   package Res is new Ricemath_Helmholtz.Results (Real);

   --  B = alphar_d (0, tau) / rho_red with tau = t_red / t.
   --  Errors: No_Value when the result is not finite.
   function Virial_B (Fluid : M.Fluid_Model; T : Real) return Res.Result;

   --  C = alphar_dd (0, tau) / rho_red^2.
   --  Errors: No_Value when the result is not finite.
   function Virial_C (Fluid : M.Fluid_Model; T : Real) return Res.Result;

   --  The temperature in [t_lo, t_hi] where B = 0, by bisection (200 steps
   --  at most). Errors: No_Value when B has the same sign at both ends.
   function Boyle_Temperature
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result;

   --  dB/dT = -(tau / t) alphar_dt (0, tau) / rho_red.
   --  Errors: No_Value when the result is not finite.
   function Virial_B_Dt (Fluid : M.Fluid_Model; T : Real) return Res.Result;

   --  mu_jt = (t dB/dT - B) / cp0 with cp0 = R (1 - tau^2 alpha0_tt).
   --  Errors: No_Value when the result is not finite.
   function Joule_Thomson_Zero_Density
     (Fluid : M.Fluid_Model; T : Real) return Res.Result;

   --  The temperature in [t_lo, t_hi] where t dB/dT - B = 0, by bisection
   --  (200 steps at most). Errors: No_Value when there is no sign change.
   function Joule_Thomson_Inversion_Zero_Density
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result;

   --  A value that is not finite is No_Value (the Rust finite_value).
   function Finite_Value (V : Real) return Res.Result;

end Ricemath_Helmholtz.Virial;
