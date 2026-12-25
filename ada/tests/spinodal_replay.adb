with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Spinodal_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   function Number (Field : String) return Long_Float;

   function Number (Field : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, V, Absent);
      return V;
   end Number;

   procedure Run
     (Path   : String;
      Values : out Natural;
      Errors : out Natural;
      Failed : out Natural)
   is
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      Table_In : constant Table := Read (Path);
      Eps      : constant Long_Float :=
        Long_Float (2.0 ** (1 - Real'Machine_Mantissa));
   begin
      Values := 0;
      Errors := 0;
      Failed := 0;
      for Row of Table_In.Rows loop
         declare
            Fluid : constant M.Fluid_Model := SR.Build (Cases, Row (2));
            Got   : constant C.Spinodal_Result :=
              C.Spinodal_Densities (Fluid, Real (Number (Row (4))));
            Ok    : Boolean;
         begin
            if Row (8) = "-" then
               Values := Values + 1;
               Ok := Got.Ok;
               if Got.Ok then
                  Ok :=
                    Within
                      (Long_Float
                         (if Natural (Number (Row (7))) = 0
                          then Got.Value.Vapor
                          else Got.Value.Liquid),
                       Number (Row (9)),
                       Number (Row (10)),
                       Number (Row (11)),
                       Eps);
               end if;
            else
               Errors := Errors + 1;
               if Got.Ok then
                  Ok := False;
               elsif Row (8) = "NoValue" then
                  Ok := Got.Failure.Kind = No_Value;
               else
                  Ok :=
                    Got.Failure.Kind = Invalid_Input
                    and then "InvalidInput:" & Value (Got.Failure.Name)
                             = Row (8);
               end if;
            end if;
            if not Ok then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line
                 ("failed spinodal row: " & Row (2) & " " & Row (4));
            end if;
         end;
      end loop;
   end Run;

end Spinodal_Replay;
