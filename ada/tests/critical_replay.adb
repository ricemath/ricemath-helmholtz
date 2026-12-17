with Fixture_Reader;
with Ricemath_Helmholtz;

package body Critical_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   procedure Run
     (Tolerance      : Long_Float;
      Critical_Rows  : out Natural;
      Spinodal_Rows  : out Natural;
      Ancillary_Rows : out Natural;
      Failed         : out Natural)
   is
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read ("tests/data/critical_point.tsv");

      function Field (Kind, Code, Name : String) return String;
      function Split
        (Text : String; Sep : Character) return String_Vectors.Vector;
      function Ancillary (Code : String) return A.Term_Array;
      function Close (Got, Want : Long_Float) return Boolean
      is (abs (Got / Want - 1.0) < Tolerance);

      function Field (Kind, Code, Name : String) return String is
      begin
         for Row of Cases.Rows loop
            if Row (1) = Kind
              and then SR.Number (Row (2)) = SR.Number (Code)
              and then Row (3) = Name
            then
               return Row (4);
            end if;
         end loop;
         raise Fixture_Error with "missing " & Kind & " " & Code;
      end Field;

      function Split
        (Text : String; Sep : Character) return String_Vectors.Vector
      is
         R     : String_Vectors.Vector;
         First : Positive := Text'First;
      begin
         for K in Text'First .. Text'Last + 1 loop
            if K > Text'Last or else Text (K) = Sep then
               R.Append (Text (First .. K - 1));
               First := K + 1;
            end if;
         end loop;
         return R;
      end Split;

      function Ancillary (Code : String) return A.Term_Array is
         Parts : constant String_Vectors.Vector :=
           Split (Field ("ancillary", Code, "terms"), ';');
         R     : A.Term_Array (1 .. Natural (Parts.Length));
      begin
         for K in R'Range loop
            declare
               Pair : constant String_Vectors.Vector := Split (Parts (K), ',');
            begin
               R (K) :=
                 (N => Real (SR.Number (Pair (Pair.First_Index))),
                  T => Real (SR.Number (Pair (Pair.First_Index + 1))));
            end;
         end loop;
         return R;
      end Ancillary;

      procedure Miss;
      function Same (Left, Right : SA.Saturation_Result) return Boolean;
      procedure Named (Got : Error; Expect : String);

      procedure Miss is
      begin
         Failed := Failed + 1;
      end Miss;

      procedure Check_Critical
        (Code : String; Out_Code : Natural; Want : Long_Float);
      procedure Check_Spinodal
        (Code : String; T : Real; Out_Code : Natural; Want : Long_Float);
      procedure Check_Ancillary
        (Code : String; T : Real; Out_Code : Natural; Want : Long_Float);
      procedure Check_Rejects;

      procedure Check_Critical
        (Code : String; Out_Code : Natural; Want : Long_Float)
      is
         Fluid : constant M.Fluid_Model := SR.Build (Cases, Code);
         Got   : constant C.Critical_Result :=
           C.Critical_Point
             (Fluid, Real (1.02) * Fluid.T_Red, Real (1.04) * Fluid.Rho_Red);
         Value : Long_Float;
      begin
         if not Got.Ok
           or else Got.Value.P <= 0.0
           or else Got.Value.Iterations > 100
         then
            Miss;
            return;
         end if;
         Value :=
           (case Out_Code is
              when 0      => Long_Float (Got.Value.T),
              when 1      => Long_Float (Got.Value.Rho),
              when others => 0.0);
         if Out_Code > 1 or else not Close (Value, Want) then
            Miss;
         else
            Critical_Rows := Critical_Rows + 1;
         end if;
      end Check_Critical;

      procedure Check_Spinodal
        (Code : String; T : Real; Out_Code : Natural; Want : Long_Float)
      is
         Fluid : constant M.Fluid_Model := SR.Build (Cases, Code);
         Got   : constant SA.Saturation_Result :=
           C.Saturation_T_From_Spinodal (Fluid, T);
         Value : Long_Float;
      begin
         if not Got.Ok then
            Miss;
            return;
         end if;
         Value :=
           (case Out_Code is
              when 0      => Long_Float (Got.Value.P),
              when 1      => Long_Float (Got.Value.Rho_L),
              when 2      => Long_Float (Got.Value.Rho_V),
              when others => 0.0);
         if Out_Code > 2 or else not Close (Value, Want) then
            Miss;
         else
            Spinodal_Rows := Spinodal_Rows + 1;
         end if;
      end Check_Spinodal;

      function Same (Left, Right : SA.Saturation_Result) return Boolean is
      begin
         if Left.Ok or else Right.Ok then
            return
              Left.Ok
              and then Right.Ok
              and then Left.Value.P = Right.Value.P
              and then Left.Value.Rho_L = Right.Value.Rho_L
              and then Left.Value.Rho_V = Right.Value.Rho_V;
         end if;
         if Left.Failure.Kind /= Right.Failure.Kind then
            return False;
         end if;
         if Left.Failure.Kind = Invalid_Input
           and then Value (Left.Failure.Name) /= Value (Right.Failure.Name)
         then
            return False;
         end if;
         return Value (Left.Failure.Reason) = Value (Right.Failure.Reason);
      end Same;

      procedure Check_Ancillary
        (Code : String; T : Real; Out_Code : Natural; Want : Long_Float)
      is
         Fluid  : constant M.Fluid_Model := SR.Build (Cases, Code);
         Liquid : constant A.Term_Array := Ancillary ("2");
         Vapor  : constant A.Term_Array := Ancillary ("3");
         Rl     : constant A.Res.Result :=
           A.Ancillary_Liquid_Density
             (Liquid, Fluid.T_Crit, Fluid.Rho_Crit, T);
         Rv     : constant A.Res.Result :=
           A.Ancillary_Vapor_Density (Vapor, Fluid.T_Crit, Fluid.Rho_Crit, T);
         Got    : constant SA.Saturation_Result :=
           C.Saturation_T_From_Ancillary (Fluid, Liquid, Vapor, T);
         Direct : SA.Saturation_Result;
         Value  : Long_Float;
      begin
         if not Rl.Ok or else not Rv.Ok then
            Miss;
            return;
         end if;
         Direct := SA.Saturation_T (Fluid, T, Rl.Value, Rv.Value);
         if not Same (Got, Direct) then
            Miss;
            return;
         end if;
         if not Got.Ok then
            return;
         end if;
         Value :=
           (case Out_Code is
              when 0      => Long_Float (Got.Value.P),
              when 1      => Long_Float (Got.Value.Rho_L),
              when 2      => Long_Float (Got.Value.Rho_V),
              when others => 0.0);
         if Out_Code > 2 or else not Close (Value, Want) then
            Miss;
         else
            Ancillary_Rows := Ancillary_Rows + 1;
         end if;
      end Check_Ancillary;

      procedure Named (Got : Error; Expect : String) is
      begin
         if Got.Kind /= Invalid_Input or else Value (Got.Name) /= Expect then
            Miss;
         end if;
      end Named;

      procedure Check_Rejects is
         Fluid : constant M.Fluid_Model := SR.Build (Cases, "1");
         Zero  : constant C.Critical_Result :=
           C.Critical_Point (Fluid, 0.0, Fluid.Rho_Red);
         Neg   : constant C.Critical_Result :=
           C.Critical_Point (Fluid, Fluid.T_Red, -1.0);
         High  : constant C.Critical_Result :=
           C.Critical_Point (Fluid, Fluid.T_Red, 2.0 * Fluid.Rho_Max);
         Cold  : constant SA.Saturation_Result :=
           C.Saturation_T_From_Spinodal (Fluid, 0.0);
         At_C  : constant SA.Saturation_Result :=
           C.Saturation_T_From_Spinodal (Fluid, Fluid.T_Crit);
         Fit   : constant SA.Saturation_Result :=
           C.Saturation_T_From_Ancillary
             (Fluid, Ancillary ("2"), Ancillary ("3"), 0.0);
         Hot   : constant SA.Saturation_Result :=
           C.Saturation_T_From_Ancillary
             (Fluid, Ancillary ("2"), Ancillary ("3"), Fluid.T_Crit);
      begin
         if Zero.Ok then
            Miss;
         else
            Named (Zero.Failure, "t0");
         end if;
         if Neg.Ok then
            Miss;
         else
            Named (Neg.Failure, "rho0");
         end if;
         if High.Ok then
            Miss;
         else
            Named (High.Failure, "rho0");
         end if;
         if Cold.Ok then
            Miss;
         else
            Named (Cold.Failure, "t");
         end if;
         if At_C.Ok then
            Miss;
         else
            Named (At_C.Failure, "t");
         end if;
         if Fit.Ok or else Hot.Ok then
            Miss;
         end if;
      end Check_Rejects;
   begin
      Critical_Rows := 0;
      Spinodal_Rows := 0;
      Ancillary_Rows := 0;
      Failed := 0;
      for Row of Rows.Rows loop
         declare
            Name : constant String := Row (1);
            Code : constant String := Row (2);
            T    : constant Real := Real (SR.Number (Row (3)));
            Outs : constant Natural := Natural (SR.Number (Row (4)));
            Want : constant Long_Float := SR.Number (Row (5));
         begin
            if Name = "critical_point" then
               Check_Critical (Code, Outs, Want);
            elsif Name = "saturation_t_from_spinodal" then
               Check_Spinodal (Code, T, Outs, Want);
            elsif Name = "saturation_t_from_ancillary" then
               Check_Ancillary (Code, T, Outs, Want);
            else
               Miss;
            end if;
         end;
      end loop;
      Check_Rejects;
   end Run;

end Critical_Replay;
