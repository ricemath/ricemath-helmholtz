package body Ricemath_Helmholtz.Measures is

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when No_Note     =>
            return "";

         when Near_Limit  =>
            return "near_limit: " & Value (N.Input);

         when Unavailable =>
            return "unavailable: " & Value (N.Input);
      end case;
   end Image;

   function Value_Of (U : Uncertain) return Real is
   begin
      if U.Info.Kind = Unavailable then
         raise Unavailable_Output with Image (U.Info);
      end if;
      return U.Value;
   end Value_Of;

   function Propagate_One (G, U : Real) return Real is
   begin
      return abs (G) * U;
   end Propagate_One;

end Ricemath_Helmholtz.Measures;
