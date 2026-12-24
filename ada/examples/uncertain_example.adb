--  Plain and measured calls of the ancillary functions, with unqualified
--  literals. Each line: name, t, u, value, std_dev, gradient, note or error.
--  The coefficient set is made up; it is not a real fluid.

with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Ancillary;

procedure Uncertain_Example is
   package A is new Ricemath_Helmholtz.Ancillary (Long_Float);
   use type A.Res.Result;

   Terms : constant A.Term_Array :=
     [(N => -4.0, T => 1.5), (N => 1.25, T => 2.5), (N => 0.75, T => 1.75)];

   procedure Put (X : Long_Float) is
      Buffer : String (1 .. 40);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 17, Exp => 3);
      Ada.Text_IO.Put (Buffer & ' ');
   end Put;

   procedure Show
     (Name : String; Plain : A.Res.Result; Item : A.Meas.Uncertain;
      T, U : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & ' ');
      Put (T);
      Put (U);
      if not Plain.Ok then
         Ada.Text_IO.Put_Line ("plain-error");
      elsif not Item.Ok then
         Ada.Text_IO.Put_Line
           ("error " & Ricemath_Helmholtz.Message (Item.Failure));
      else
         Put (Plain.Value);
         Put (Item.Value);
         Put (Item.Std_Dev);
         Put (Item.Gradient);
         Ada.Text_IO.Put_Line ("note " & A.Meas.Image (Item.Info));
      end if;
   end Show;

   procedure Row (T, U : Long_Float) is
      M : constant A.Meas.Measured := (Value => T, Std_Dev => U);
   begin
      Show
        ("ancillary_pressure",
         A.Ancillary_Pressure (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Pressure (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("ancillary_pressure_dt",
         A.Ancillary_Pressure_Dt (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Pressure_Dt (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("ancillary_liquid_density",
         A.Ancillary_Liquid_Density (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Liquid_Density (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("ancillary_liquid_density_dt",
         A.Ancillary_Liquid_Density_Dt (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Liquid_Density_Dt (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("ancillary_vapor_density",
         A.Ancillary_Vapor_Density (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Vapor_Density (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("ancillary_vapor_density_dt",
         A.Ancillary_Vapor_Density_Dt (Terms, 250.0, 2.0e6, T),
         A.Ancillary_Vapor_Density_Dt (Terms, 250.0, 2.0e6, M), T, U);
      Show
        ("surface_tension",
         A.Surface_Tension (Terms, 250.0, T),
         A.Surface_Tension (Terms, 250.0, M), T, U);
      Show
        ("surface_tension_dt",
         A.Surface_Tension_Dt (Terms, 250.0, T),
         A.Surface_Tension_Dt (Terms, 250.0, M), T, U);
   end Row;

begin
   --  Plain calls, with unqualified literals: no change to the call.
   declare
      P : constant A.Res.Result := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
   begin
      pragma Assert (P.Ok);
      null;
   end;
   Row (100.0, 0.5);
   Row (100.0, 2.0);
   Row (200.0, 0.5);
   Row (200.0, 2.0);
   Row (240.5, 0.5);
   Row (240.5, 2.0);
   Row (200.0, 0.0);
   Row (200.0, -1.0);
   Row (200.0, Long_Float'Last * 2.0);
   Row (249.5, 0.5);
   Row (300.0, 0.5);
end Uncertain_Example;
