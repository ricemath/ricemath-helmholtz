--  A result is a value or an error. Generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Results
  with SPARK_Mode => Off
  --  Off: units with float arithmetic are not proved.
is

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Success (V : Real) return Result
   is (Ok => True, Value => V);

   function Failed (E : Error) return Result
   is (Ok => False, Failure => E);

end Ricemath_Helmholtz.Results;
