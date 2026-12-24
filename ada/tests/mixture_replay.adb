with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Fixture_Reader;

package body Mixture_Replay is

   Eps : constant Long_Float := 64.0 * Long_Float (Real'Model_Epsilon);

   --  The made-up data of the Rust tests (see go/mixture_test.go).
   Pure : constant M.Pure_Array (1 .. 3) :=
     [(200.0, 8000.0), (300.0, 5000.0), (400.0, 3000.0)];

   Gerg : constant M.Gerg_Pair_Array (1 .. 3) :=
     [(1.25, 0.875, 0.75, 1.125),
      (0.875, 1.25, 1.5, 0.75),
      (1.0625, 0.9375, 0.9375, 1.0625)];

   Lj : constant M.Lj_Pair_Array (1 .. 3) :=
     [(-12.5, 2.0**(-16)), (8.0, -(2.0**(-17))), (4.0, 2.0**(-18))];

   Ideal_Power_1 : aliased constant I.Power_Array := [(0.75, -0.5)];
   Ideal_Power_2 : aliased constant I.Power_Array := [(-0.25, 1.5)];
   Ideal_Power_3 : aliased constant I.Power_Array := [(0.125, 2.0)];
   Planck_1      : aliased constant I.Planck_Array := [(1.5, 2.0)];
   Planck_2      : aliased constant I.Planck_Array := [(0.5, 1.0)];
   Planck_3      : aliased constant I.Planck_Array := [(2.0, 0.5)];

   Power_1 : aliased constant F.Power_Array :=
     [(0.5, 1, 0.5, 0, 0.0), (-1.25, 2, 1.5, 1, 1.0)];
   Power_2 : aliased constant F.Power_Array :=
     [(-0.75, 1, 0.5, 0, 0.0), (-0.5, 2, 1.5, 1, 1.0)];
   Power_3 : aliased constant F.Power_Array :=
     [(0.25, 1, 0.5, 0, 0.0), (-1.75, 2, 1.5, 1, 1.0)];

   Parts : constant M.Component_Array (1 .. 3) :=
     [(Pure (1),
       0.5,
       -0.25,
       2.5,
       Ideal_Power_1'Access,
       Planck_1'Access,
       (Power_1'Access, null, null)),
      (Pure (2),
       -1.0,
       0.5,
       3.0,
       Ideal_Power_2'Access,
       Planck_2'Access,
       (Power_2'Access, null, null)),
      (Pure (3),
       0.25,
       1.0,
       3.5,
       Ideal_Power_3'Access,
       Planck_3'Access,
       (Power_3'Access, null, null))];

   Dep_Power_A : aliased constant F.Power_Array :=
     [(0.5, 1, 0.5, 0, 0.0), (-0.25, 2, 1.5, 1, 1.0)];
   Dep_Power_B : aliased constant F.Power_Array :=
     [(-0.125, 3, 0.75, 0, 0.0)];
   --  N, T, Eta, Epsilon, Beta, Gamma, D.
   Dep_Gerg_A  : aliased constant M.Gerg_Array :=
     [(0.375, 1.25, 1.0, 0.5, 0.75, 0.5, 2)];
   Dep_Gerg_B  : aliased constant M.Gerg_Array :=
     [(0.625, 2.0, 0.5, 0.25, 0.25, 0.75, 1),
      (-0.5, 1.0, 1.25, 0.5, 0.5, 0.25, 3)];

   Dep : constant M.Departure_Array (1 .. 3) :=
     [(0.75, Dep_Power_A'Access, Dep_Gerg_A'Access),
      (1.25, Dep_Power_A'Access, Dep_Gerg_A'Access),
      (1.0, Dep_Power_B'Access, Dep_Gerg_B'Access)];

   Reduced : constant M.Reducing := (320.0, 5120.0);

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Num (Text : String) return Long_Float;
   function Agrees (Got : Real; Want : Long_Float) return Boolean;
   function Case_X (Name : String) return M.Real_Array;
   function Derivs_Slot (D : F.Derivs; K : Natural) return Real;
   function Fields (Line : String) return Fixture_Reader.String_Vectors.Vector;
   procedure Count (Ok : Boolean; Rows, Failed : in out Natural);
   procedure Reducing_Rows (Rows, Failed : in out Natural);
   procedure Alpha_Rows (Rows, Failed : in out Natural);
   function Row_Agrees
     (Line : String; D : F.Derivs; Dx : M.Real_Array) return Boolean;
   procedure Departure_Rows (Rows, Failed : in out Natural);
   procedure Bad_Inputs (Bad : in out Natural);

   function Num (Text : String) return Long_Float is
      V      : Long_Float;
      Absent : Boolean;
   begin
      Fixture_Reader.Parse (Text, V, Absent);
      return V;
   end Num;

   function Agrees (Got : Real; Want : Long_Float) return Boolean
   is (abs (Long_Float (Got) - Want) <= Eps * Long_Float'Max (abs Want, 1.0));

   function Case_X (Name : String) return M.Real_Array
   is (if Name = "binary"
       then [0.25, 0.75]
       elsif Name = "ternary"
       then [0.25, 0.375, 0.375]
       else [1.0, 0.0]);

   function Derivs_Slot (D : F.Derivs; K : Natural) return Real
   is (case K is
         when 0      => D.A,
         when 1      => D.A_D,
         when 2      => D.A_T,
         when 3      => D.A_DD,
         when 4      => D.A_DT,
         when others => D.A_TT);

   --  The fields of a tab separated line.
   function Fields (Line : String) return Fixture_Reader.String_Vectors.Vector
   is
      Result : Fixture_Reader.String_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for K in Line'First .. Line'Last + 1 loop
         if K > Line'Last or else Line (K) = Tab then
            Result.Append (Line (First .. K - 1));
            First := K + 1;
         end if;
      end loop;
      return Result;
   end Fields;

   procedure Count (Ok : Boolean; Rows, Failed : in out Natural) is
   begin
      Rows := Rows + 1;
      if not Ok then
         Failed := Failed + 1;
      end if;
   end Count;

   procedure Reducing_Rows (Rows, Failed : in out Natural) is
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/mixture.tsv");
   begin
      for Row of T.Rows loop
         if Row (1) = "reducing_gerg" or else Row (1) = "reducing_lj" then
            declare
               X      : constant M.Real_Array := Case_X (Row (2));
               N      : constant Positive := X'Length;
               Pairs  : constant Natural := N * (N - 1) / 2;
               K      : constant Natural := Natural (Num (Row (4)));
               Dt     : M.Real_Array (1 .. N);
               Drho   : M.Real_Array (1 .. N);
               Value  : M.Reducing;
               Status : F.Check_Result;
            begin
               if Row (1) = "reducing_gerg" then
                  M.Reducing_Gerg
                    (X,
                     Pure (1 .. N),
                     Gerg (1 .. Pairs),
                     Dt,
                     Drho,
                     Value,
                     Status);
               else
                  M.Reducing_Lj
                    (X,
                     Pure (1 .. N),
                     Lj (1 .. Pairs),
                     Dt,
                     Drho,
                     Value,
                     Status);
               end if;
               Count
                 (Status.Ok
                  and then Agrees
                             ((if Row (3) = "t_r"
                               then Value.T_R
                               elsif Row (3) = "rho_r"
                               then Value.Rho_R
                               elsif Row (3) = "dt_r"
                               then Dt (1 + K)
                               else Drho (1 + K)),
                              Num (Row (5))),
                  Rows,
                  Failed);
            end;
         end if;
      end loop;
   end Reducing_Rows;

   procedure Alpha_Rows (Rows, Failed : in out Natural) is
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/mixture.tsv");
   begin
      for Row of T.Rows loop
         if Row (1) = "mixture_alpha" then
            declare
               X      : constant M.Real_Array := Case_X (Row (2));
               N      : constant Positive := X'Length;
               K      : constant Natural := Natural (Num (Row (4)));
               Da0    : M.Real_Array (1 .. N);
               Dar    : M.Real_Array (1 .. N);
               Value  : M.Alpha;
               Status : F.Check_Result;
            begin
               M.Mixture_Alpha
                 (X,
                  Parts (1 .. N),
                  Reduced,
                  0.5,
                  1.25,
                  Da0,
                  Dar,
                  Value,
                  Status);
               Count
                 (Status.Ok
                  and then Agrees
                             ((if Row (3) = "ideal"
                               then Derivs_Slot (Value.Ideal, K)
                               elsif Row (3) = "residual"
                               then Derivs_Slot (Value.Residual, K)
                               elsif Row (3) = "da0"
                               then Da0 (1 + K)
                               else Dar (1 + K)),
                              Num (Row (5))),
                  Rows,
                  Failed);
            end;
         end if;
      end loop;
   end Alpha_Rows;

   --  A row of departure.tsv: 6 derivatives, then the composition slopes.
   function Row_Agrees
     (Line : String; D : F.Derivs; Dx : M.Real_Array) return Boolean
   is
      V  : constant Fixture_Reader.String_Vectors.Vector := Fields (Line);
      Ok : Boolean := Natural (V.Length) = 8 + Dx'Length;
   begin
      if Ok then
         for K in 0 .. 5 loop
            Ok := Ok and then Agrees (Derivs_Slot (D, K), Num (V (3 + K)));
         end loop;
         for K in Dx'Range loop
            Ok := Ok and then Agrees (Dx (K), Num (V (8 + K)));
         end loop;
      end if;
      return Ok;
   end Row_Agrees;

   procedure Departure_Rows (Rows, Failed : in out Natural) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/departure.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            V    : constant Fixture_Reader.String_Vectors.Vector :=
              Fields (Line);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then (V (1) = "departure"
                        or else V (1) = "mixture_alpha_departure")
            then
               declare
                  X      : constant M.Real_Array := Case_X (V (2));
                  N      : constant Positive := X'Length;
                  Pairs  : constant Natural := N * (N - 1) / 2;
                  Dx     : M.Real_Array (1 .. N);
                  Da0    : M.Real_Array (1 .. N);
                  Value  : F.Derivs;
                  Alpha  : M.Alpha;
                  Status : F.Check_Result;
               begin
                  if V (1) = "departure" then
                     M.Departure
                       (X, Dep (1 .. Pairs), 1.25, 0.875, Dx, Value, Status);
                  else
                     M.Mixture_Alpha_Departure
                       (X,
                        Parts (1 .. N),
                        Reduced,
                        Dep (1 .. Pairs),
                        0.5,
                        1.25,
                        Da0,
                        Dx,
                        Alpha,
                        Status);
                     Value := Alpha.Residual;
                  end if;
                  Count (Status.Ok and then Row_Agrees (Line, Value, Dx),
                         Rows,
                         Failed);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Departure_Rows;

   --  The bad inputs of the Rust tests: each must be an error. A missed
   --  error counts 1. A zero departure factor must give a zero sum.
   procedure Bad_Inputs (Bad : in out Natural) is
      Dt, Drho, Dx : M.Real_Array (1 .. 2);
      Value        : M.Reducing;
      D            : F.Derivs;
      Status       : F.Check_Result;
      Half         : constant M.Real_Array := [0.5, 0.5];
      Not_One      : constant M.Real_Array := [0.5, 0.25];
      No_Pairs     : constant M.Gerg_Pair_Array (1 .. 0) := [];
      Zero_Beta    : constant M.Gerg_Pair_Array (1 .. 1) :=
        [(0.0, 1.0, 1.0, 1.0)];
      Zero_F       : constant M.Departure_Array (1 .. 1) :=
        [(0.0, Dep_Power_A'Access, Dep_Gerg_A'Access)];
   begin
      M.Reducing_Gerg
        (Not_One, Pure (1 .. 2), Gerg (1 .. 1), Dt, Drho, Value, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Reducing_Gerg
        (Half, Pure (1 .. 2), No_Pairs, Dt, Drho, Value, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Reducing_Gerg
        (Half, Pure (1 .. 2), Zero_Beta, Dt, Drho, Value, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Departure (Half, Dep (1 .. 1), -1.0, 1.0, Dx, D, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Departure (Half, Dep (1 .. 1), 1.0, 0.0, Dx, D, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Departure (Half, Dep (1 .. 2), 1.0, 1.0, Dx, D, Status);
      Bad := Bad + (if Status.Ok then 1 else 0);
      M.Departure (Half, Zero_F, 1.25, 0.875, Dx, D, Status);
      Bad :=
        Bad
        + (if Status.Ok and then D.A = 0.0 and then Dx (1) = 0.0 then 0 else 1);
   end Bad_Inputs;

   procedure Run (Rows, Failed, Bad : out Natural) is
   begin
      Rows := 0;
      Failed := 0;
      Bad := 0;
      Reducing_Rows (Rows, Failed);
      Alpha_Rows (Rows, Failed);
      Departure_Rows (Rows, Failed);
      Bad_Inputs (Bad);
   end Run;

end Mixture_Replay;
