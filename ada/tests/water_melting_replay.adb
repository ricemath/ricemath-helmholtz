with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Water_Melting_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   function Ice_Of (Name : String) return W.Ice_Form
   is (if Name = "Ih"
       then W.Ih
       elsif Name = "III"
       then W.III
       elsif Name = "V"
       then W.V
       elsif Name = "VI"
       then W.VI
       else W.VII);

   function Number (Field : String) return Long_Float;

   function Number (Field : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, V, Absent);
      return V;
   end Number;

   --  The temperature of a row; nan and inf are made at run time.
   function Temperature (Field : String) return Real;

   function Temperature (Field : String) return Real is
      Big : Real := Real'Last;
   begin
      if Field = "inf" then
         Big := Big * 2.0;
         return Big;
      elsif Field = "-inf" then
         Big := Big * (-2.0);
         return Big;
      elsif Field = "nan" then
         Big := Big * 2.0;
         return Big - Big;
      end if;
      return Real (Number (Field));
   end Temperature;

   procedure Run
     (Tol_Column : Positive;
      Rows       : out Natural;
      Errors     : out Natural;
      Failed     : out Natural)
   is
      Table_In : constant Table := Read ("tests/data/water_melting.tsv");
   begin
      Rows := 0;
      Errors := 0;
      Failed := 0;
      for Row of Table_In.Rows loop
         declare
            Name  : constant String := Row (1);
            T     : constant Real := Temperature (Row (3));
            Is_Rg : constant Boolean := Name = "melting_range";
            Ok    : Boolean := True;
            Want  : Long_Float := 0.0;
            Got   : Long_Float := 0.0;
            Skip  : Boolean := False;
            Tol   : Long_Float := 0.0;
         begin
            if Row (4) /= "-" then
               declare
                  R : constant W.Res.Result :=
                    (if Name = "melting_pressure"
                     then W.Melting_Pressure (Ice_Of (Row (2)), T)
                     else W.Sublimation_Pressure (T));
               begin
                  Errors := Errors + 1;
                  Ok :=
                    not R.Ok
                    and then R.Failure.Kind = Invalid_Input
                    and then Value (R.Failure.Name) = "t";
               end;
            else
               Want := Number (Row (5));
               Tol := Number (Row (Tol_Column));
               if Want < 1.0E-30 and then Real'Digits < 10 then
                  Skip := True;
               elsif Is_Rg then
                  declare
                     L : constant W.Range_Values :=
                       W.Melting_Range (Ice_Of (Row (2)));
                  begin
                     Got := Long_Float (if Row (3) = "0" then L.Lo else L.Hi);
                     Tol := 1.0E-6;
                  end;
               elsif Name = "melting_pressure" then
                  if Tol > 0.05 then
                     Skip := True;
                  else
                     declare
                        R : constant W.Res.Result :=
                          W.Melting_Pressure (Ice_Of (Row (2)), T);
                     begin
                        Ok := R.Ok;
                        if R.Ok then
                           Got := Long_Float (R.Value);
                        end if;
                     end;
                  end if;
               else
                  declare
                     R : constant W.Res.Result := W.Sublimation_Pressure (T);
                  begin
                     Ok := R.Ok;
                     if R.Ok then
                        Got := Long_Float (R.Value);
                     end if;
                  end;
               end if;
               Ok := Ok and then (Skip or else abs (Got - Want) <= Tol * Want);
            end if;
            if not Skip then
               Rows := Rows + 1;
            end if;
            if not Ok then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line
                 ("failed row: " & Name & " " & Row (2) & " " & Row (3));
            end if;
         end;
      end loop;
   end Run;

end Water_Melting_Replay;
