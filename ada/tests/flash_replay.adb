with Ada.Text_IO;
with Ricemath_Helmholtz;

package body Flash_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   function Number (Field : String) return Long_Float is
      X      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, X, Absent);
      return X;
   end Number;

   --  Want is the error text of the row: NoValue or InvalidInput:<name>.
   function Passes (Want : String; Fail : Error) return Boolean
   is (if Want = "NoValue"
       then Fail.Kind = No_Value
       else
         Fail.Kind = Invalid_Input
         and then Value (Fail.Name) = Want (Want'First + 13 .. Want'Last));

   --  The output of a flash_pt row: 0 rho, 1 phase, 2 .. 14 the state.
   function Pt_Output (V : FL.Pt_Values; K : Natural) return Real is
      Arr : constant array (0 .. 14) of Real :=
        [V.Rho,
         Real (Flash_Phase'Pos (V.Phase)),
         V.State.P,
         V.State.Z,
         V.State.U,
         V.State.H,
         V.State.S,
         V.State.A,
         V.State.G,
         V.State.Cv,
         V.State.Cp,
         V.State.W,
         V.State.Dp_Drho,
         V.State.Dp_Dt,
         V.State.Ln_Phi];
   begin
      return Arr (K);
   end Pt_Output;

   procedure Run
     (File   : String;
      Name   : String;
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
      for Row of Values.Rows when Row (1) = Name loop
         declare
            Fluid : constant M.Fluid_Model := Build (Cases, Row (2));
            A2    : constant Real := Real (Number (Row (3)));
            A3    : constant Real := Real (Number (Row (4)));
            Y     : Long_Float := 0.0;
            Ok    : Boolean := False;
            Fail  : Error;
            Good  : Boolean;
         begin
            if Name = "flash_pt" then
               declare
                  Got : constant FL.Pt_Result := FL.Flash_Pt (Fluid, A2, A3);
               begin
                  Ok := Got.Ok;
                  if Ok then
                     Y :=
                       Long_Float
                         (Pt_Output (Got.Value, Natural (Number (Row (5)))));
                  else
                     Fail := Got.Failure;
                  end if;
               end;
            else
               declare
                  Got : constant V.Res.Result :=
                    (if Name = "virial_b"
                     then V.Virial_B (Fluid, A2)
                     elsif Name = "virial_c"
                     then V.Virial_C (Fluid, A2)
                     else V.Boyle_Temperature (Fluid, A2, A3));
               begin
                  Ok := Got.Ok;
                  if Ok then
                     Y := Long_Float (Got.Value);
                  else
                     Fail := Got.Failure;
                  end if;
               end;
            end if;
            Rows := Rows + 1;
            if Row (9) /= "-" then
               Errors := Errors + 1;
               Good := not Ok and then Passes (Row (9), Fail);
            else
               Good :=
                 Ok
                 and then Within
                            (Y,
                             Number (Row (10)),
                             Number (Row (11)),
                             Number (Row (12)),
                             Eps);
            end if;
            if not Good then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line
                 ("failed row: " & Row (1) & " " & Row (2));
            end if;
         end;
      end loop;
   end Run;

end Flash_Replay;
