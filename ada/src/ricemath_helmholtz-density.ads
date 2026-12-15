--  The density from (p, T) of src/density.rs: the root of p (T, rho) = p of
--  the asked phase. P in Pa, T in K, the result in mol/m^3.
--  Errors, in this order: the fluid, then p and t (finite, > 0).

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
package Ricemath_Helmholtz.Density with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   package Res is new Ricemath_Helmholtz.Results (Real);

   --  The Rust Phase: the root of largest density, the root of least
   --  density, or the root of least Gibbs energy.
   type Root_Phase is (Root_Liquid, Root_Vapor, Root_Stable);

   --  The mechanically stable roots (dp/drho > 0) in (0, rho_max], found by
   --  Newton steps (200 at most) from p / (R t) and from rho_max.
   --  Vapor: the vapor root, else the liquid root. Liquid: the reverse.
   --  Stable: the root of least Gibbs energy (the vapor root on a tie).
   --  Errors: No_Value when no branch gives a root, or when the Gibbs energy
   --  of a root is not finite.
   function Density_Pt
     (Fluid : M.Fluid_Model; P, T : Real; Phase : Root_Phase)
      return Res.Result;

end Ricemath_Helmholtz.Density;
