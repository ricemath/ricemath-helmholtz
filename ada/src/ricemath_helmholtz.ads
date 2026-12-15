--  Ricemath_Helmholtz: Ada port of the Rust crate ricemath-helmholtz.
--  Units are molar SI. An error is a value, not an exception.

package Ricemath_Helmholtz
  with SPARK_Mode => On
is

   Version : constant String := "0.1.2";

   --  The three kinds of error of the Rust enum Error.
   type Status_Kind is (Invalid_Input, No_Value, No_Convergence);

   Max_Text : constant := 96;
   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A text with a fixed capacity, so that no allocation is needed.
   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function Make (S : String) return Text
   with Pre => S'Length <= Max_Text and then S'First = 1;

   function Value (T : Text) return String
   with Post => Value'Result'Length = T.Length;

   --  One record for each variant of the Rust Error.
   type Error (Kind : Status_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   with
     Pre =>
       Name'Length <= Max_Text
       and then Reason'Length <= Max_Text
       and then Name'First = 1
       and then Reason'First = 1;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text and then Reason'First = 1;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text and then Reason'First = 1;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

   --  The phase of a fluid (Rust enum Phase) and of a flash (FlashPhase).
   type Phase is (Liquid, Vapor, Supercritical);
   type Flash_Phase is (Flash_Liquid, Flash_Vapor, Flash_Supercritical);

   --  A result is a value or an error. Generic over the float type.
   generic
      type Real is digits <>;
   package Results with
       SPARK_Mode => Off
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

   end Results;

end Ricemath_Helmholtz;
