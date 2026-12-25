with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Water_Transport_Replay is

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

   function Make_Nan (Big : Real) return Real;

   function Make_Nan (Big : Real) return Real is
      Inf : constant Real := Big * 2.0;
   begin
      return Inf - Inf;
   end Make_Nan;

   function Num (Field : String) return Real
   is (Real (Number (Field)));

   procedure Run
     (Viscosity_Col    : Positive;
      Conductivity_Col : Positive;
      Rows             : out Natural;
      Failed           : out Natural)
   is
      Visc : constant Table := Read ("tests/data/water_viscosity.tsv");
      Cond : constant Table := Read ("tests/data/water_conductivity.tsv");

      procedure Check
        (Label : String; R : W.Res.Result; Want, Rel : Long_Float);
      procedure Refused (Label : String; R : W.Res.Result; Field : String);

      procedure Check
        (Label : String; R : W.Res.Result; Want, Rel : Long_Float) is
      begin
         Rows := Rows + 1;
         if not R.Ok or else abs (Long_Float (R.Value) - Want) > Rel * Want
         then
            Failed := Failed + 1;
            Ada.Text_IO.Put_Line ("failed row: " & Label);
         end if;
      end Check;

      procedure Refused (Label : String; R : W.Res.Result; Field : String) is
      begin
         Rows := Rows + 1;
         if R.Ok
           or else R.Failure.Kind /= Invalid_Input
           or else Value (R.Failure.Name) /= Field
         then
            Failed := Failed + 1;
            Ada.Text_IO.Put_Line ("not refused: " & Label);
         end if;
      end Refused;
   begin
      Rows := 0;
      Failed := 0;
      for Row of Visc.Rows loop
         Check
           (Row (1) & " " & Row (2) & " " & Row (3),
            (if Row (1) = "water_viscosity"
             then W.Water_Viscosity (Num (Row (2)), Num (Row (3)))
             else
               W.Water_Viscosity_Enhanced
                 (Num (Row (2)), Num (Row (3)), Num (Row (4)), Num (Row (5)))),
            Number (Row (6)),
            Number (Row (Viscosity_Col)));
      end loop;
      for Row of Cond.Rows loop
         declare
            C : constant W.Conductivity_Critical :=
              (Cp          => Num (Row (4)),
               Cv          => Num (Row (5)),
               Viscosity   => Num (Row (6)),
               Drho_Dp     => Num (Row (7)),
               Drho_Dp_Ref => Num (Row (8)));
         begin
            Check
              (Row (1) & " " & Row (2) & " " & Row (3),
               (if Row (1) = "water_conductivity"
                then W.Water_Conductivity (Num (Row (2)), Num (Row (3)))
                else
                  W.Water_Conductivity_Enhanced
                    (Num (Row (2)), Num (Row (3)), C)),
               Number (Row (9)),
               Number (Row (Conductivity_Col)));
         end;
      end loop;
      declare
         Nan   : constant Real := Make_Nan (Real'Last);
         Valid : constant W.Conductivity_Critical :=
           (Cp          => 10000.0,
            Cv          => 3000.0,
            Viscosity   => 0.00004,
            Drho_Dp     => 0.001,
            Drho_Dp_Ref => 0.000_001);
         Bad   : W.Conductivity_Critical := Valid;
      begin
         Refused ("visc t", W.Water_Viscosity (0.0, 1.0), "t");
         Refused ("visc rho", W.Water_Viscosity (298.15, -1.0), "rho");
         Refused ("visc nan", W.Water_Viscosity (298.15, Nan), "rho");
         Refused
           ("visc ddp",
            W.Water_Viscosity_Enhanced (647.35, 322.0, -1.0, 0.0),
            "drho_dp");
         Refused
           ("visc ddp ref",
            W.Water_Viscosity_Enhanced (647.35, 322.0, 1.0, -1.0),
            "drho_dp_ref");
         Refused ("cond t", W.Water_Conductivity (-1.0, 1.0), "t");
         Refused ("cond rho", W.Water_Conductivity (298.15, -1.0), "rho");
         Bad.Cv := 20000.0;
         Refused
           ("cond cv>cp",
            W.Water_Conductivity_Enhanced (647.35, 322.0, Bad),
            "cv");
         Bad := Valid;
         Bad.Viscosity := 0.0;
         Refused
           ("cond viscosity",
            W.Water_Conductivity_Enhanced (647.35, 322.0, Bad),
            "viscosity");
         Bad := Valid;
         Bad.Cp := Nan;
         Refused
           ("cond cp",
            W.Water_Conductivity_Enhanced (647.35, 322.0, Bad),
            "cp");
      end;
   end Run;

end Water_Transport_Replay;
