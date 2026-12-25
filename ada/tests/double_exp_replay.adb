with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Double_Exp_Replay is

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

   function Terms (Set : String) return R.Double_Exp_Array;

   function Terms (Set : String) return R.Double_Exp_Array is
      A : constant R.Double_Exp_Term :=
        (N  => 0.75,
         D  => 1,
         T  => -0.5,
         Ld => 1,
         Gd => 0.5,
         Lt => 1,
         Gt => 0.25);
      B : constant R.Double_Exp_Term :=
        (N  => -0.25,
         D  => 2,
         T  => 1.25,
         Ld => 2,
         Gd => 0.25,
         Lt => 3,
         Gt => 0.5);
   begin
      if Set = "1" then
         return [A];
      elsif Set = "2" then
         return [B];
      end if;
      return [A, B];
   end Terms;

   procedure Run
     (Path   : String;
      Values : out Natural;
      Errors : out Natural;
      Failed : out Natural)
   is
      Table_In : constant Table := Read (Path);
      Eps      : constant Long_Float :=
        Long_Float (2.0**(1 - Real'Machine_Mantissa));
      Big      : Real := Real'Last;
   begin
      Values := 0;
      Errors := 0;
      Failed := 0;
      for Row of Table_In.Rows loop
         declare
            Ts  : R.Double_Exp_Array := Terms (Row (2));
            Mut : constant String := Row (3);
            Ok  : Boolean;
         begin
            if Mut = "n" then
               Big := Big * 2.0;
               Ts (Ts'First).N := Big - Big;
            elsif Mut = "d" then
               Ts (Ts'First).D := 0;
            elsif Mut = "ld" then
               Ts (Ts'First).Ld := 65;
            elsif Mut = "gd" then
               Ts (Ts'First).Gd := 0.0;
            elsif Mut = "lt" then
               Ts (Ts'First).Lt := 0;
            elsif Mut = "gt" then
               Ts (Ts'First).Gt := 0.0;
            end if;
            declare
               Res : constant F.Derivs_Result :=
                 R.Double_Exp_Terms
                   (Ts, Real (Number (Row (4))), Real (Number (Row (5))));
            begin
               if Row (8) = "-" then
                  Values := Values + 1;
                  Ok := Res.Ok;
                  if Res.Ok then
                     declare
                        V : constant F.Derivs := Res.Value;
                        Y : constant Long_Float :=
                          Long_Float
                            (case Natural (Number (Row (7))) is
                               when 0      => V.A,
                               when 1      => V.A_D,
                               when 2      => V.A_T,
                               when 3      => V.A_DD,
                               when 4      => V.A_DT,
                               when others => V.A_TT);
                     begin
                        Ok :=
                          Within
                            (Y,
                             Number (Row (9)),
                             Number (Row (10)),
                             Number (Row (11)),
                             Eps);
                     end;
                  end if;
               else
                  Errors := Errors + 1;
                  Ok :=
                    not Res.Ok
                    and then Res.Failure.Kind = Invalid_Input
                    and then "InvalidInput:" & Value (Res.Failure.Name)
                             = Row (8);
               end if;
            end;
            if not Ok then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line ("failed row: " & Row (2) & " " & Mut);
            end if;
         end;
      end loop;
   end Run;

end Double_Exp_Replay;
