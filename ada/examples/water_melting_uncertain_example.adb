--  Plain and measured calls of the melting and sublimation functions.
--  Each line: name, t, u, value, std_dev, gradient, note or error.

with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Water_Melting;

procedure Water_Melting_Uncertain_Example is
   package W is new Ricemath_Helmholtz.Water_Melting (Long_Float);

   procedure Put (X : Long_Float) is
      Buffer : String (1 .. 40);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 17, Exp => 3);
      Ada.Text_IO.Put (Buffer & ' ');
   end Put;

   procedure Show
     (Name : String; Plain : W.Res.Result; Item : W.Meas.Uncertain;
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
         Ada.Text_IO.Put_Line ("note " & W.Meas.Image (Item.Info));
      end if;
   end Show;

   procedure Ice (Form : W.Ice_Form; Name : String; T, U : Long_Float) is
      M : constant W.Meas.Measured := (Value => T, Std_Dev => U);
   begin
      Show (Name, W.Melting_Pressure (Form, T), W.Melting_Pressure (Form, M),
            T, U);
   end Ice;

   procedure Sub (T, U : Long_Float) is
      M : constant W.Meas.Measured := (Value => T, Std_Dev => U);
   begin
      Show ("sublimation_pressure", W.Sublimation_Pressure (T),
            W.Sublimation_Pressure (M), T, U);
   end Sub;

   procedure Both (Form : W.Ice_Form; Name : String; T : Long_Float) is
   begin
      Ice (Form, Name, T, 0.5);
      Ice (Form, Name, T, 2.0);
   end Both;
begin
   Both (W.Ih, "melting_pressure_Ih", 255.0);
   Both (W.Ih, "melting_pressure_Ih", 260.0);
   Both (W.Ih, "melting_pressure_Ih", 270.0);
   Both (W.III, "melting_pressure_III", 252.0);
   Both (W.III, "melting_pressure_III", 254.0);
   Both (W.III, "melting_pressure_III", 256.0);
   Both (W.V, "melting_pressure_V", 258.0);
   Both (W.V, "melting_pressure_V", 265.0);
   Both (W.V, "melting_pressure_V", 273.0);
   Both (W.VI, "melting_pressure_VI", 280.0);
   Both (W.VI, "melting_pressure_VI", 300.0);
   Both (W.VI, "melting_pressure_VI", 350.0);
   Both (W.VII, "melting_pressure_VII", 360.0);
   Both (W.VII, "melting_pressure_VII", 400.0);
   Both (W.VII, "melting_pressure_VII", 700.0);
   Sub (60.0, 0.5);
   Sub (60.0, 2.0);
   Sub (150.0, 0.5);
   Sub (150.0, 2.0);
   Sub (230.0, 0.5);
   Sub (230.0, 2.0);
   --  Exact input, a bad std dev, a near-limit input and a plain error.
   Ice (W.Ih, "melting_pressure_Ih", 260.0, 0.0);
   Ice (W.Ih, "melting_pressure_Ih", 260.0, -1.0);
   Ice (W.Ih, "melting_pressure_Ih", 251.5, 0.5);
   Sub (300.0, 0.5);
end Water_Melting_Uncertain_Example;
