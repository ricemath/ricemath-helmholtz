--  The float operations that the formulas need (the Rust Float trait).
--  The math functions come from Ada.Numerics.Generic_Elementary_Functions;
--  no libm source is ported, so the last bits can differ from Rust.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Float_Ops with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   function Is_Finite (V : Real) return Boolean;

   function Sqrt (V : Real) return Real;

   function Exp (V : Real) return Real;

   --  e^V - 1, accurate also for small V.
   function Exp_M1 (V : Real) return Real;

   function Ln (V : Real) return Real;

   --  ln(1 + V), accurate also for small V.
   function Ln_1P (V : Real) return Real;

   --  V ** Y with pow (0, 0) = 1 and pow (0, Y > 0) = 0, as in Rust.
   function Pow_F (V, Y : Real) return Real;

   --  V * A + B (two roundings; Ada has no fused multiply-add).
   function Mul_Add (V, A, B : Real) return Real;

   --  V ** K by K multiplications in order: r = 1; r = r * V.
   function Powi (V : Real; K : Natural) return Real;

end Ricemath_Helmholtz.Float_Ops;
