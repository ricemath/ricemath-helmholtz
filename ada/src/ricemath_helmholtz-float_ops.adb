with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Helmholtz.Float_Ops is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Sqrt (V : Real) return Real is
   begin
      return (if V = 0.0 then V else Fn.Sqrt (V));
   end Sqrt;

   function Exp (V : Real) return Real is
   begin
      return Fn.Exp (V);
   end Exp;

   function Ln (V : Real) return Real is
   begin
      return Fn.Log (V);
   end Ln;

   --  The correction x / ln(u) * (u - 1) removes the rounding of u = e^x.
   function Exp_M1 (V : Real) return Real is
      U : constant Real := Fn.Exp (V);
   begin
      if U = 1.0 then
         return V;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      elsif abs V > 0.5 then
         return U - 1.0;
      else
         return (U - 1.0) * V / Fn.Log (U);
      end if;
   end Exp_M1;

   function Ln_1P (V : Real) return Real is
      U : constant Real := 1.0 + V;
   begin
      if U = 1.0 then
         return V;
      elsif abs V > 0.5 then
         return Fn.Log (U);
      else
         return Fn.Log (U) * V / (U - 1.0);
      end if;
   end Ln_1P;

   function Pow_F (V, Y : Real) return Real is
      --  A variable, so that the compiler does not fold the overflow.
      Big : constant Real := Real'Last * (if Y = Y then 1.0 else 0.0);
   begin
      if Y = 0.0 then
         return 1.0;
      elsif V = 0.0 then
         return (if Y > 0.0 then 0.0 else Big * 2.0);
      elsif V > 0.0 then
         return Fn."**" (V, Y);
      elsif Real'Floor (Y) = Y then
         --  A negative base: the sign comes from the parity of Y.
         return
           (if Real'Remainder (Y, 2.0) = 0.0
            then Fn."**" (-V, Y)
            else -Fn."**" (-V, Y));
      else
         return Big * 2.0 - Big * 2.0;
      end if;
   end Pow_F;

   function Mul_Add (V, A, B : Real) return Real is
   begin
      return V * A + B;
   end Mul_Add;

   function Powi (V : Real; K : Natural) return Real is
      R : Real := 1.0;
   begin
      for I in 1 .. K loop
         R := R * V;
      end loop;
      return R;
   end Powi;

end Ricemath_Helmholtz.Float_Ops;
