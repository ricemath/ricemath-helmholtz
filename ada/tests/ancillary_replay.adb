with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Ancillary_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   function Number (Field : String) return Long_Float;

   function Terms_Of (Cases : Table; Code : Long_Float) return A.Term_Array;

   function Call
     (Name : String; Terms : A.Term_Array; T_Crit, X_Crit, T : Real)
      return A.Res.Result;

   function Number (Field : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, V, Absent);
      return V;
   end Number;

   --  The terms of set Code in cases.tsv: "n,t;n,t;...".
   function Terms_Of (Cases : Table; Code : Long_Float) return A.Term_Array is
   begin
      for Row of Cases.Rows loop
         if Row (1) = "ancillary"
           and then Number (Row (2)) = Code
           and then Row (3) = "terms"
         then
            declare
               Text  : constant String := Row (4);
               Count : constant Positive :=
                 Ada.Strings.Fixed.Count (Text, ";") + 1;
               Out_T : A.Term_Array (1 .. Count);
               First : Positive := Text'First;
               Index : Positive := 1;
            begin
               for I in Text'First .. Text'Last + 1 loop
                  if I > Text'Last or else Text (I) = ';' then
                     declare
                        Pair  : constant String := Text (First .. I - 1);
                        Comma : constant Natural :=
                          Ada.Strings.Fixed.Index (Pair, ",");
                     begin
                        Out_T (Index) :=
                          (N => Real (Number (Pair (Pair'First .. Comma - 1))),
                           T => Real (Number (Pair (Comma + 1 .. Pair'Last))));
                     end;
                     Index := Index + 1;
                     First := I + 1;
                  end if;
               end loop;
               return Out_T;
            end;
         end if;
      end loop;
      raise Fixture_Error with "no ancillary set" & Code'Image;
   end Terms_Of;

   function Call
     (Name : String; Terms : A.Term_Array; T_Crit, X_Crit, T : Real)
      return A.Res.Result is
   begin
      if Name = "ancillary_pressure" then
         return A.Ancillary_Pressure (Terms, T_Crit, X_Crit, T);
      elsif Name = "ancillary_liquid_density" then
         return A.Ancillary_Liquid_Density (Terms, T_Crit, X_Crit, T);
      else
         return A.Ancillary_Vapor_Density (Terms, T_Crit, X_Crit, T);
      end if;
   end Call;

   procedure Run
     (File   : String;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural)
   is
      Cases  : constant Table := Read ("tests/fixtures/cases.tsv");
      Values : constant Table := Read ("tests/fixtures/" & File);
   begin
      Rows := 0;
      Errors := 0;
      Failed := 0;
      for Row of Values.Rows loop
         declare
            Name : constant String := Row (1);
         begin
            if Name
               in "ancillary_pressure"
                | "ancillary_liquid_density"
                | "ancillary_vapor_density"
            then
               declare
                  R    : constant A.Res.Result :=
                    Call
                      (Name,
                       Terms_Of (Cases, Number (Row (2))),
                       Real (Number (Row (3))),
                       Real (Number (Row (4))),
                       Real (Number (Row (5))));
                  Ok   : Boolean;
                  Want : constant String := Row (9);
               begin
                  Rows := Rows + 1;
                  if Row (9) /= "-" then
                     Errors := Errors + 1;
                     Ok :=
                       not R.Ok
                       and then (if Want'Length > 13
                                   and then Want
                                              (Want'First .. Want'First + 12)
                                            = "InvalidInput:"
                                 then
                                   R.Failure.Kind = Invalid_Input
                                   and then Value (R.Failure.Name)
                                            = Want
                                                (Want'First + 13 .. Want'Last)
                                 else R.Failure.Kind /= Invalid_Input);
                  else
                     Ok :=
                       R.Ok
                       and then Within
                                  (Long_Float (R.Value),
                                   Number (Row (10)),
                                   Number (Row (11)),
                                   Number (Row (12)),
                                   Eps);
                  end if;
                  if not Ok then
                     Failed := Failed + 1;
                     Ada.Text_IO.Put_Line
                       ("failed row: " & Name & " " & Row (2) & " " & Row (5));
                  end if;
               end;
            end if;
         end;
      end loop;
   end Run;

end Ancillary_Replay;
