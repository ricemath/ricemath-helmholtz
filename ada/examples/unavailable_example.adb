--  Unavailable outputs: one output has an Unavailable note, one is usable.
--  Reading the value of the first raises Unavailable_Output; the second reads.
--  The coefficient set is made up; it is not a real fluid.

with Ada.Text_IO;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Ancillary;

procedure Unavailable_Example is
   package A is new Ricemath_Helmholtz.Ancillary (Long_Float);
   use Ricemath_Helmholtz;

   Bad : constant A.Meas.Uncertain :=
     (Ok       => True,
      Value    => 1.0,
      Std_Dev  => 0.0,
      Gradient => 0.0,
      Info     => (Kind => A.Meas.Unavailable, Input => Make ("jump")));

   Good : constant A.Meas.Uncertain :=
     (Ok       => True,
      Value    => 2.0,
      Std_Dev  => 0.5,
      Gradient => 1.0,
      Info     => (Kind => A.Meas.No_Note, Input => Make ("")));

   Terms : constant A.Term_Array := [(N => -4.0, T => 1.5)];
   P     : constant A.Res.Result :=
     A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
begin
   Ada.Text_IO.Put_Line ("note " & A.Meas.Image (Bad.Info));
   begin
      Ada.Text_IO.Put_Line
        ("read-bad " & Boolean'Image (A.Meas.Value_Of (Bad) > 0.0));
   exception
      when A.Meas.Unavailable_Output =>
         Ada.Text_IO.Put_Line ("raised");
   end;
   if A.Meas.Value_Of (Good) = 2.0 then
      Ada.Text_IO.Put_Line ("good-readable");
   end if;
   if P.Ok then
      Ada.Text_IO.Put_Line ("plain-literal-ok");
   end if;
end Unavailable_Example;
