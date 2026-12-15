with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Density;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Virial;

package body Example_Program is

   package F is new Ricemath_Helmholtz.Fluid (Long_Float);
   package I is new Ricemath_Helmholtz.Ideal (Long_Float);
   package M is new Ricemath_Helmholtz.Model (Long_Float, F, I);
   package R is new Ricemath_Helmholtz.Residual (Long_Float, F);
   package D is new Ricemath_Helmholtz.Density (Long_Float, F, I, M, R);
   package V is new Ricemath_Helmholtz.Virial (Long_Float, F, I, M, R);

   --  A made-up model with one residual term. It is not a real fluid.
   Terms : constant F.Power_Access :=
     new F.Power_Array'[(0.1, 1, 0.0, 0, 0.0)];

   Fluid : constant M.Fluid_Model :=
     (1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 10.0, 0.0, 0.0, 1.0,
      null, null, (Terms, null, null));

   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 16);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Left);
   end Image;

   function Report return String is
      Nl  : constant Character := Ada.Characters.Latin_1.LF;
      B   : constant V.Res.Result := V.Virial_B (Fluid, 10.0);
      Rho : constant D.Res.Result :=
        D.Density_Pt (Fluid, 10.0, 10.0, D.Root_Stable);
      Bad : constant V.Res.Result := V.Virial_B (Fluid, -1.0);
   begin
      if not B.Ok or else not Rho.Ok or else Bad.Ok then
         return "unexpected result" & Nl;
      end if;
      return
        "B at 10 K: " & Image (B.Value) & " m^3/mol" & Nl
        & "Density at 10 Pa and 10 K: " & Image (Rho.Value) & " mol/m^3" & Nl
        & "Error: " & Ricemath_Helmholtz.Message (Bad.Failure) & Nl;
   end Report;

end Example_Program;
