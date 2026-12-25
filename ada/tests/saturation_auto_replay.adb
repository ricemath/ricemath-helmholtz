with Fixture_Reader;
with Ricemath_Helmholtz;

package body Saturation_Auto_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   procedure Run
     (Path   : String;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural)
   is
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Data  : constant Table := Read (Path);

      function Fit (Code : String; Factor : Long_Float) return A.Term_Array;
      function Fit (Code : String; Factor : Long_Float) return A.Term_Array is
         Text : String_Vectors.Vector;
      begin
         for Row of Cases.Rows loop
            if Row (1) = "ancillary"
              and then SR.Number (Row (2)) = SR.Number (Code)
              and then Row (3) = "terms"
            then
               Text.Append (Row (4));
            end if;
         end loop;
         declare
            S     : constant String := Text (Text.First_Index);
            Count : Natural := 1;
            R     : A.Term_Array (1 .. 16);
            First : Positive := S'First;
            Last  : Natural := 0;
         begin
            for K in S'Range loop
               if S (K) = ';' then
                  Count := Count + 1;
               end if;
            end loop;
            for K in S'First .. S'Last + 1 loop
               if K > S'Last or else S (K) = ';' then
                  declare
                     Pair  : constant String := S (First .. K - 1);
                     Comma : Natural := Pair'First;
                  begin
                     while Pair (Comma) /= ',' loop
                        Comma := Comma + 1;
                     end loop;
                     Last := Last + 1;
                     R (Last) :=
                       (N =>
                          Real
                            (Float
                               (SR.Number (Pair (Pair'First .. Comma - 1))
                                * Factor)),
                        T => Real (SR.Number (Pair (Comma + 1 .. Pair'Last))));
                     First := K + 1;
                  end;
               end if;
            end loop;
            return R (1 .. Count);
         end;
      end Fit;

      function Same_Error (Got : Error; Want : String) return Boolean;
      function Same_Error (Got : Error; Want : String) return Boolean is
         Prefix : constant String := "InvalidInput:";
      begin
         if Want'Length > Prefix'Length
           and then Want (Want'First .. Want'First + Prefix'Length - 1)
                    = Prefix
         then
            return
              Got.Kind = Invalid_Input
              and then Value (Got.Name)
                       = Want (Want'First + Prefix'Length .. Want'Last);
         end if;
         return Got.Kind = No_Value;
      end Same_Error;

      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
   begin
      Rows := 0;
      Errors := 0;
      Failed := 0;
      for Row of Data.Rows loop
         declare
            Name   : constant String := Row (1);
            Fluid  : constant M.Fluid_Model := SR.Build (Cases, Row (2));
            P      : constant Real := Real (SR.Number (Row (4)));
            Low    : constant Real := Real (SR.Number (Row (5)));
            Factor : constant Long_Float := SR.Number (Row (6));
            Outs   : constant Natural := Natural (SR.Number (Row (7)));
            Press  : constant A.Term_Array := Fit ("1", 1.0);
            Liq    : constant A.Term_Array := Fit ("2", Factor);
            Vap    : constant A.Term_Array := Fit ("3", 1.0);
            Ok     : Boolean := False;
            Fail   : Error;
            Got    : Long_Float := 0.0;
         begin
            Rows := Rows + 1;
            if Name = "ancillary_temperature" then
               declare
                  R : constant A.Res.Result :=
                    A.Ancillary_Temperature
                      (Press, Fluid.T_Crit, Fluid.P_Crit, Low, P);
               begin
                  Ok := R.Ok;
                  if R.Ok then
                     Got := Long_Float (R.Value);
                  else
                     Fail := R.Failure;
                  end if;
               end;
            else
               declare
                  R : constant SP.Saturation :=
                    SPA.Saturation_P_From_Ancillary
                      (Fluid, Press, Liq, Vap, Low, P);
               begin
                  Ok := R.Ok;
                  if R.Ok then
                     Got :=
                       Long_Float
                         (case Outs is
                            when 0      => R.T,
                            when 1      => R.Rho_L,
                            when others => R.Rho_V);
                  else
                     Fail := R.Failure;
                  end if;
               end;
            end if;
            if Row (8) = "-" then
               if not Ok
                 or else not Within
                               (Got,
                                SR.Number (Row (9)),
                                SR.Number (Row (10)),
                                SR.Number (Row (11)),
                                Eps)
               then
                  Failed := Failed + 1;
               end if;
            else
               Errors := Errors + 1;
               if Ok or else not Same_Error (Fail, Row (8)) then
                  Failed := Failed + 1;
               end if;
            end if;
         end;
      end loop;
   end Run;

end Saturation_Auto_Replay;
