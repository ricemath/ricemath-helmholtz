--  The residual part of src/residual.rs: the sums of the power, Gaussian
--  and non-analytic terms, and alphar. Dens (delta) and Tau are dimensionless.
--  Errors, in this order: the terms, then delta (finite, >= 0), then tau
--  (finite, > 0). A derivative that is not finite is No_Value.

with Ricemath_Helmholtz.Fluid;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
package Ricemath_Helmholtz.Residual with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   --  Sum of n delta^d tau^t exp (-gamma delta^l) and its derivatives.
   function Power_Terms
     (Terms : F.Power_Access; Dens, Tau : Real) return F.Derivs_Result;

   --  Sum of n delta^d tau^t exp (-eta (delta - eps)^2 - beta (tau - gam)^2).
   function Gauss_Terms
     (Terms : F.Gauss_Access; Dens, Tau : Real) return F.Derivs_Result;

   --  The non-analytic terms of the IAPWS-95 form. Delta = 0 (delta = 1 and
   --  tau = 1) is No_Value.
   function Nonanalytic_Terms
     (Terms : F.Nonanalytic_Access; Dens, Tau : Real) return F.Derivs_Result;

   --  n delta^d tau^t exp (-gd delta^ld) exp (-gt tau^lt). D and Ld are
   --  1 to 64, Lt is above 0, Gd and Gt are finite and above 0.
   type Double_Exp_Term is record
      N, T, Gd, Gt : Real;
      D, Ld, Lt    : Natural;
   end record;

   type Double_Exp_Array is array (Positive range <>) of Double_Exp_Term;

   --  Sum of the terms and their six partial derivatives, in array order.
   --  Errors, in this order: the first bad term field (n, d, t, ld, gd, lt,
   --  gt), then delta, then tau; No_Value for a derivative that is not
   --  finite. An empty array gives zero.
   function Double_Exp_Terms
     (Terms : Double_Exp_Array; Dens, Tau : Real) return F.Derivs_Result;

   --  alphar = the three sums above, added in that order.
   function Alphar
     (Res : F.Residual_Part; Dens, Tau : Real) return F.Derivs_Result;

end Ricemath_Helmholtz.Residual;
