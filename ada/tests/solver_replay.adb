with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Helmholtz;

package body Solver_Replay is

   use Ricemath_Helmholtz;
   use Fixture_Reader;

   function Number (Field : String) return Long_Float;
   function Split
     (Text : String; Sep : Character) return String_Vectors.Vector;
   function Field (Cases : Table; Kind, Code, Name : String) return String;
   function Terms (Text : String) return Row_Vectors.Vector;
   function Ideal_Powers (T : Row_Vectors.Vector) return I.Power_Array;
   function Ideal_Plancks (T : Row_Vectors.Vector) return I.Planck_Array;
   function Powers (T : Row_Vectors.Vector) return F.Power_Array;
   function Gausses (T : Row_Vectors.Vector) return F.Gauss_Array;
   function Nonanalytics (T : Row_Vectors.Vector) return F.Nonanalytic_Array;
   function Build (Cases : Table; Code : String) return M.Fluid_Model;
   function Passes
     (Want : String; Ok : Boolean; Kind : Status_Kind; Name : String)
      return Boolean;
   function Number (Field : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Parse (Field, V, Absent);
      return V;
   end Number;

   function Split (Text : String; Sep : Character) return String_Vectors.Vector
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

   function Field (Cases : Table; Kind, Code, Name : String) return String is
   begin
      for Row of Cases.Rows loop
         if Row (1) = Kind
           and then Number (Row (2)) = Number (Code)
           and then Row (3) = Name
         then
            return Row (4);
         end if;
      end loop;
      raise Fixture_Error with "no field " & Kind & " " & Code & " " & Name;
   end Field;

   --  The terms of a cases.tsv field: "-" gives none.
   function Terms (Text : String) return Row_Vectors.Vector is
      R : Row_Vectors.Vector;
   begin
      if Text /= "-" then
         for Item of Split (Text, ';') loop
            R.Append (Split (Item, ','));
         end loop;
      end if;
      return R;
   end Terms;

   function Num (V : String_Vectors.Vector; K : Natural) return Real
   is (Real (Number (V (V.First_Index + K))));

   function Count (V : Row_Vectors.Vector) return Natural
   is (Natural (V.Length));

   function Ideal_Powers (T : Row_Vectors.Vector) return I.Power_Array is
      R : I.Power_Array (1 .. Count (T));
   begin
      for K in R'Range loop
         R (K) := (N => Num (T (K), 0), T => Num (T (K), 1));
      end loop;
      return R;
   end Ideal_Powers;

   function Ideal_Plancks (T : Row_Vectors.Vector) return I.Planck_Array is
      R : I.Planck_Array (1 .. Count (T));
   begin
      for K in R'Range loop
         R (K) := (V => Num (T (K), 0), Theta => Num (T (K), 1));
      end loop;
      return R;
   end Ideal_Plancks;

   function Powers (T : Row_Vectors.Vector) return F.Power_Array is
      R : F.Power_Array (1 .. Count (T));
   begin
      for K in R'Range loop
         R (K) :=
           (N     => Num (T (K), 0),
            D     => Natural (Number (T (K) (T (K).First_Index + 1))),
            T     => Num (T (K), 2),
            L     => Natural (Number (T (K) (T (K).First_Index + 3))),
            Gamma => Num (T (K), 4));
      end loop;
      return R;
   end Powers;

   function Gausses (T : Row_Vectors.Vector) return F.Gauss_Array is
      R : F.Gauss_Array (1 .. Count (T));
   begin
      for K in R'Range loop
         R (K) :=
           (N       => Num (T (K), 0),
            D       => Natural (Number (T (K) (T (K).First_Index + 1))),
            T       => Num (T (K), 2),
            Eta     => Num (T (K), 3),
            Beta    => Num (T (K), 4),
            Gamma   => Num (T (K), 5),
            Epsilon => Num (T (K), 6));
      end loop;
      return R;
   end Gausses;

   function Nonanalytics (T : Row_Vectors.Vector) return F.Nonanalytic_Array is
      R : F.Nonanalytic_Array (1 .. Count (T));
   begin
      for K in R'Range loop
         R (K) :=
           (N     => Num (T (K), 0),
            A     => Num (T (K), 1),
            B     => Num (T (K), 2),
            Beta  => Num (T (K), 3),
            Big_A => Num (T (K), 4),
            Big_B => Num (T (K), 5),
            Big_C => Num (T (K), 6),
            Big_D => Num (T (K), 7));
      end loop;
      return R;
   end Nonanalytics;

   --  The fluid of a code of tests/fixtures/cases.tsv.
   function Build (Cases : Table; Code : String) return M.Fluid_Model is
      function One (Name : String) return String
      is (Field (Cases, "fluid", Code, Name));
      function Scalar (Name : String) return Real
      is (Real (Number (One (Name))));
      function Set (Kind, Name : String) return Row_Vectors.Vector
      is (if Number (One (Kind)) = 0.0
          then Row_Vectors.Empty_Vector
          else Terms (Field (Cases, Kind, One (Kind), Name)));
      Ideal_Code : constant String := One ("ideal");
      Const      : constant String_Vectors.Vector :=
        Split (Field (Cases, "ideal", Ideal_Code, "const"), ',');
   begin
      return
        (T_Red        => Scalar ("t_red"),
         Rho_Red      => Scalar ("rho_red"),
         R            => Scalar ("r"),
         Molar_Mass   => Scalar ("molar_mass"),
         T_Crit       => Scalar ("t_crit"),
         P_Crit       => Scalar ("p_crit"),
         Rho_Crit     => Scalar ("rho_crit"),
         Rho_Max      => Scalar ("rho_max"),
         A1           => Num (Const, 0),
         A2           => Num (Const, 1),
         C            => Num (Const, 2),
         Ideal_Power  =>
           new I.Power_Array'
             (Ideal_Powers
                (Terms (Field (Cases, "ideal", Ideal_Code, "power")))),
         Ideal_Planck =>
           new I.Planck_Array'
             (Ideal_Plancks
                (Terms (Field (Cases, "ideal", Ideal_Code, "planck")))),
         Residual     =>
           (Power       =>
              new F.Power_Array'
                (Powers
                   (Terms (Field (Cases, "power", One ("power"), "terms")))),
            Gauss       =>
              new F.Gauss_Array'(Gausses (Set ("gauss", "terms"))),
            Nonanalytic =>
              new F.Nonanalytic_Array'
                (Nonanalytics (Set ("nonanalytic", "terms")))));
   end Build;

   --  Want is the error text of the row, "-" for a value.
   function Passes
     (Want : String; Ok : Boolean; Kind : Status_Kind; Name : String)
      return Boolean is
   begin
      if Want = "NoValue" then
         return not Ok and then Kind = No_Value;
      end if;
      return
        not Ok
        and then Kind = Invalid_Input
        and then Name = Want (Want'First + 13 .. Want'Last);
   end Passes;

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
      Good   : Boolean;
   begin
      Rows := 0;
      Errors := 0;
      Failed := 0;
      for Row of Values.Rows loop
         if Row (1) = Name then
            declare
               Fluid : constant M.Fluid_Model := Build (Cases, Row (2));
               P     : constant Real := Real (Number (Row (3)));
               T     : constant Real := Real (Number (Row (4)));
               O     : constant Long_Float := Number (Row (10));
               Y     : Long_Float := 0.0;
               Ok    : Boolean;
               Kind  : Status_Kind := No_Value;
               Bad   : Text;
            begin
               if Name = "density_pt" then
                  declare
                     Phase : constant D.Root_Phase :=
                       D.Root_Phase'Val (Natural (Number (Row (5))));
                     Got   : constant D.Res.Result :=
                       D.Density_Pt (Fluid, P, T, Phase);
                  begin
                     Ok := Got.Ok;
                     if Ok then
                        Y := Long_Float (Got.Value);
                     else
                        Kind := Got.Failure.Kind;
                        if Kind = Invalid_Input then
                           Bad := Got.Failure.Name;
                        end if;
                     end if;
                  end;
               else
                  declare
                     Got : constant S.Saturation :=
                       S.Saturation_P
                         (Fluid,
                          P,
                          T,
                          Real (Number (Row (5))),
                          Real (Number (Row (6))));
                  begin
                     Ok := Got.Ok;
                     if Ok then
                        Y :=
                          Long_Float
                            (case Natural (Number (Row (7))) is
                               when 0      => Got.T,
                               when 1      => Got.Rho_L,
                               when others => Got.Rho_V);
                     else
                        Kind := Got.Failure.Kind;
                        if Kind = Invalid_Input then
                           Bad := Got.Failure.Name;
                        end if;
                     end if;
                  end;
               end if;
               Rows := Rows + 1;
               if Row (9) /= "-" then
                  Errors := Errors + 1;
                  Good := Passes (Row (9), Ok, Kind, Value (Bad));
               else
                  Good :=
                    Ok
                    and then Within
                               (Y,
                                O,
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
         end if;
      end loop;
   end Run;

   procedure Run_State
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
      for Row of Values.Rows loop
         if Row (1) = Name then
            declare
               Fluid : constant M.Fluid_Model := Build (Cases, Row (2));
               T     : constant Real := Real (Number (Row (3)));
               Out_K : constant Natural :=
                 Natural (Number (Row (if Name = "state" then 5 else 6)));
               Y     : Long_Float := 0.0;
               Ok    : Boolean;
               Fail  : Error;
            begin
               if Name = "state" then
                  declare
                     Got : constant ST.State_Result :=
                       ST.State_At (Fluid, T, Real (Number (Row (4))));
                  begin
                     Ok := Got.Ok;
                     if Ok then
                        Y := Long_Float (ST.To_Array (Got.Value) (Out_K));
                     else
                        Fail := Got.Failure;
                     end if;
                  end;
               else
                  declare
                     Got : constant SA.Saturation_Result :=
                       SA.Saturation_T
                         (Fluid,
                          T,
                          Real (Number (Row (4))),
                          Real (Number (Row (5))));
                  begin
                     Ok := Got.Ok;
                     if Ok then
                        Y :=
                          Long_Float
                            (case Out_K is
                               when 0      => Got.Value.P,
                               when 1      => Got.Value.Rho_L,
                               when others => Got.Value.Rho_V);
                     else
                        Fail := Got.Failure;
                     end if;
                  end;
               end if;
               Rows := Rows + 1;
               if Row (9) /= "-" then
                  Errors := Errors + 1;
               end if;
               if not (if Row (9) /= "-"
                       then
                         not Ok
                         and then Passes
                                    (Row (9),
                                     Ok,
                                     Fail.Kind,
                                     (if Fail.Kind = Invalid_Input
                                      then Value (Fail.Name)
                                      else ""))
                       else
                         Ok
                         and then Within
                                    (Y,
                                     Number (Row (10)),
                                     Number (Row (11)),
                                     Number (Row (12)),
                                     Eps))
               then
                  Failed := Failed + 1;
                  Ada.Text_IO.Put_Line
                    ("failed row: " & Row (1) & " " & Row (2));
               end if;
            end;
         end if;
      end loop;
   end Run_State;

end Solver_Replay;
