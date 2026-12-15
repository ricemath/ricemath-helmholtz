with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Float_Ops;

package body Ideal_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   function Number (Field : String) return Long_Float;
   function Pairs (Text : String) return I.Planck_Array;
   function To_Power (P : I.Planck_Array) return I.Power_Array;
   function Field
     (Cases : Table; Code : Long_Float; Kind : String) return String;
   procedure Sets (Code : String; S, C : out I.Planck_Array);
   function Passes
     (R                : I.Derivs_Result;
      Want             : String;
      Index            : Natural;
      O, Scale, K, Eps : Long_Float) return Boolean;

   function Number (Field : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, V, Absent);
      return V;
   end Number;

   --  The pairs "a,b;c,d" of a cases.tsv field ("-" gives no pair).
   function Pairs (Text : String) return I.Planck_Array is
      Count : constant Natural :=
        (if Text = "-" then 0 else Ada.Strings.Fixed.Count (Text, ";") + 1);
      Out_P : I.Planck_Array (1 .. Count);
      First : Positive := Text'First;
      Index : Positive := 1;
   begin
      for K in Text'First .. Text'Last + 1 loop
         if Count > 0 and then (K > Text'Last or else Text (K) = ';') then
            declare
               Pair  : constant String := Text (First .. K - 1);
               Comma : constant Natural := Ada.Strings.Fixed.Index (Pair, ",");
            begin
               Out_P (Index) :=
                 (V     => Real (Number (Pair (Pair'First .. Comma - 1))),
                  Theta => Real (Number (Pair (Comma + 1 .. Pair'Last))));
            end;
            Index := Index + 1;
            First := K + 1;
         end if;
      end loop;
      return Out_P;
   end Pairs;

   function To_Power (P : I.Planck_Array) return I.Power_Array is
      R : I.Power_Array (P'Range);
   begin
      for K in P'Range loop
         R (K) := (N => P (K).V, T => P (K).Theta);
      end loop;
      return R;
   end To_Power;

   --  The text of field Kind of ideal set Code in cases.tsv.
   function Field
     (Cases : Table; Code : Long_Float; Kind : String) return String is
   begin
      for Row of Cases.Rows loop
         if Row (1) = "ideal"
           and then Number (Row (2)) = Code
           and then Row (3) = Kind
         then
            return Row (4);
         end if;
      end loop;
      raise Fixture_Error with "no ideal set" & Code'Image;
   end Field;

   --  The sinh and cosh term sets that the Rust sinh_cosh test builds.
   procedure Sets (Code : String; S, C : out I.Planck_Array) is
      Inf : constant Real := Real'Last * Ops.Exp (1.0);
   begin
      if Code = "2" then
         S := [(0.5, 40.0), (2.0, 0.25)];
         C := [(-0.5, 0.01), (1.25, 2.0)];
      else
         S := [(1.5, 0.01), (-0.25, 2.0)];
         C := [(0.75, 0.5), (0.125, 40.0)];
      end if;
      if Code = "3" then
         S (1).V := Inf - Inf;
      elsif Code = "4" then
         S (1).Theta := 0.0;
      elsif Code = "5" then
         C (1).V := Inf;
      elsif Code = "6" then
         C (1).Theta := -1.0;
      elsif Code = "7" then
         S (1).Theta := 40.0;
      end if;
   end Sets;

   --  Output 0, 1, 2 of a sinh row is a, a_t, a_tt of Derivs.
   function Slot (Out_Index : Natural) return Natural
   is (case Out_Index is
         when 0      => 0,
         when 1      => 2,
         when others => 5);

   function Pick (D : I.Derivs; Index : Natural) return Real
   is (case Index is
         when 0      => D.A,
         when 1      => D.A_D,
         when 2      => D.A_T,
         when 3      => D.A_DD,
         when 4      => D.A_DT,
         when others => D.A_TT);

   --  Pass or fail of one row; Want is the error text, "-" for a value.
   function Passes
     (R                : I.Derivs_Result;
      Want             : String;
      Index            : Natural;
      O, Scale, K, Eps : Long_Float) return Boolean is
   begin
      if Want = "-" then
         return
           R.Ok
           and then Within
                      (Long_Float (Pick (R.Value, Index)), O, Scale, K, Eps);
      elsif Want = "NoValue" then
         return not R.Ok and then R.Failure.Kind = No_Value;
      end if;
      return
        not R.Ok
        and then R.Failure.Kind = Invalid_Input
        and then Value (R.Failure.Name) = Want (Want'First + 13 .. Want'Last);
   end Passes;

   procedure Run
     (File   : String;
      Sinh   : Boolean;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural)
   is
      Cases  : constant Table := Read ("tests/fixtures/cases.tsv");
      Values : constant Table :=
        Read ((if Sinh then "tests/data/" else "tests/fixtures/") & File);
      Ok     : Boolean;
   begin
      Rows := 0;
      Errors := 0;
      Failed := 0;
      for Row of Values.Rows loop
         if Sinh then
            declare
               S, C : I.Planck_Array (1 .. 2);
            begin
               Sets (Row (2), S, C);
               Ok :=
                 Passes
                   (I.Sinh_Cosh_Terms (S, C, Real (Number (Row (4)))),
                    Row (8),
                    Slot (Natural (Number (Row (7)))),
                    Number (Row (9)),
                    Number (Row (10)),
                    Number (Row (11)),
                    Eps);
            end;
         elsif Row (1) = "alpha0" then
            declare
               Code   : constant Long_Float := Number (Row (2));
               Cst    : constant String := Field (Cases, Code, "const");
               Comma1 : constant Natural := Ada.Strings.Fixed.Index (Cst, ",");
               Comma2 : constant Natural :=
                 Ada.Strings.Fixed.Index (Cst, ",", Comma1 + 1);
            begin
               Ok :=
                 Passes
                   (I.Alpha0
                      (Real (Number (Cst (Cst'First .. Comma1 - 1))),
                       Real (Number (Cst (Comma1 + 1 .. Comma2 - 1))),
                       Real (Number (Cst (Comma2 + 1 .. Cst'Last))),
                       To_Power (Pairs (Field (Cases, Code, "power"))),
                       Pairs (Field (Cases, Code, "planck")),
                       Real (Number (Row (3))),
                       Real (Number (Row (4)))),
                    Row (9),
                    Natural (Number (Row (5))),
                    Number (Row (10)),
                    Number (Row (11)),
                    Number (Row (12)),
                    Eps);
            end;
         end if;
         if Sinh or else Row (1) = "alpha0" then
            Rows := Rows + 1;
            if Row ((if Sinh then 8 else 9)) /= "-" then
               Errors := Errors + 1;
            end if;
            if not Ok then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line ("failed row: " & Row (1) & " " & Row (2));
            end if;
         end if;
      end loop;
   end Run;

end Ideal_Replay;
