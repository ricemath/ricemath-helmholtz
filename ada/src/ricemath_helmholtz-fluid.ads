--  Types and input checks of src/fluid.rs: the derivative record, the
--  residual terms and the residual part. Errors are values.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Fluid with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   --  The six derivatives of a Helmholtz part, as the Rust Derivs.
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

   --  Ok is True, or Failure holds the first error.
   type Check_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  n delta^d tau^t exp (-gamma delta^l).
   type Power_Term is record
      N     : Real;
      D     : Natural;
      T     : Real;
      L     : Natural;
      Gamma : Real;
   end record;

   type Gauss_Term is record
      N, T, Eta, Beta, Gamma, Epsilon : Real;
      D                               : Natural;
   end record;

   type Nonanalytic_Term is record
      N, A, B, Beta, Big_A, Big_B, Big_C, Big_D : Real;
   end record;

   type Power_Array is array (Positive range <>) of Power_Term;
   type Gauss_Array is array (Positive range <>) of Gauss_Term;
   type Nonanalytic_Array is array (Positive range <>) of Nonanalytic_Term;

   type Power_Access is access constant Power_Array;
   type Gauss_Access is access constant Gauss_Array;
   type Nonanalytic_Access is access constant Nonanalytic_Array;

   --  A null access is an empty list.
   type Residual_Part is record
      Power       : Power_Access;
      Gauss       : Gauss_Access;
      Nonanalytic : Nonanalytic_Access;
   end record;

   Zero : constant Derivs := (others => 0.0);

   function Plus (X, Y : Derivs) return Derivs;

   --  No_Value when a derivative is not finite.
   function Finite (D : Derivs) return Derivs_Result;

   --  The helpers of src/error.rs. Name is the field name.
   function Check_Positive (Name : String; V : Real) return Check_Result;
   function Check_Finite (Name : String; V : Real) return Check_Result;
   function Check_Non_Negative (Name : String; V : Real) return Check_Result;
   function Check_Rule
     (Name : String; Holds : Boolean; Reason : String) return Check_Result;

   --  Errors: Invalid_Input with the first bad field, in the Rust order.
   function Check_Power (Terms : Power_Access) return Check_Result;
   function Check_Gauss (Terms : Gauss_Access) return Check_Result;
   function Check_Nonanalytic
     (Terms : Nonanalytic_Access) return Check_Result;

   --  Residual.check: power, then Gaussian, then non-analytic terms.
   function Check_Residual (R : Residual_Part) return Check_Result;

end Ricemath_Helmholtz.Fluid;
