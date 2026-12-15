--  Ideal-gas part of src/ideal.rs: alpha0 and its derivatives, and the
--  generalized sinh and cosh terms. Dens (delta) and Tau are dimensionless.
--  Errors, in this order: a1, a2, c, each power term (n, t), each
--  Planck-Einstein term (v, theta), then delta and tau (finite, > 0).
--  A derivative that is not finite is No_Value.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Ideal with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  The six derivatives, in the order of the Rust Derivs.to_array.
   type Derivs is record
      A, A_D, A_T, A_DD, A_DT, A_TT : Real := 0.0;
   end record;

   type Derivs_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Derivs;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  n tau^t.
   type Power_Term is record
      N, T : Real;
   end record;

   --  v ln (1 - exp (-theta tau)).
   type Planck_Term is record
      V, Theta : Real;
   end record;

   type Power_Array is array (Positive range <>) of Power_Term;
   type Planck_Array is array (Positive range <>) of Planck_Term;

   --  alpha0 = ln delta + a1 + a2 tau + c ln tau + sum n tau^t
   --           + sum v ln (1 - exp (-theta tau)).
   function Alpha0
     (A1, A2, C : Real;
      Power     : Power_Array;
      Planck    : Planck_Array;
      Dens      : Real;
      Tau       : Real) return Derivs_Result;

   --  sum v ln (sinh (theta tau)) - sum v ln (cosh (theta tau)).
   --  Density derivatives are zero. Errors: v then theta of each term
   --  (sinh terms first), then tau.
   function Sinh_Cosh_Terms
     (Sinh, Cosh : Planck_Array; Tau : Real) return Derivs_Result;

end Ricemath_Helmholtz.Ideal;
