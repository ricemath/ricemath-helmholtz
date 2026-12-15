package body Ricemath_Helmholtz
  with SPARK_Mode => On
is

   function Make (S : String) return Text is
      R : Text;
   begin
      R.Length := S'Length;
      R.Data (1 .. S'Length) := S;
      return R;
   end Make;

   function Value (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Value;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind => Invalid_Input, Reason => Make (Reason), Name => Make (Name));
   end Invalid_Input_Error;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Reason => Make (Reason));
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
   begin
      return (Kind => No_Convergence, Reason => Make (Reason));
   end No_Convergence_Error;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input  =>
            return "invalid input " & Value (E.Name) & ": " & Value (E.Reason);

         when No_Value       =>
            return "no value: " & Value (E.Reason);

         when No_Convergence =>
            return "no convergence: " & Value (E.Reason);
      end case;
   end Message;

end Ricemath_Helmholtz;
