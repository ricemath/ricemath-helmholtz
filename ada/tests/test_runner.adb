with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ada.Directories;
with Fixture_Reader;
with Ricemath_Helmholtz;
with Ricemath_Helmholtz.Float_Ops;
with Ricemath_Helmholtz.Ancillary;
with Ancillary_Replay;
with Ricemath_Helmholtz.Ideal;
with Ideal_Replay;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Density;
with Ricemath_Helmholtz.Saturation_P;
with Ricemath_Helmholtz.State;
with Ricemath_Helmholtz.Saturation;
with Solver_Replay;
with Flash_Replay;
with Ricemath_Helmholtz.Virial;
with Ricemath_Helmholtz.Flash;
with Ricemath_Helmholtz.Critical;
with Critical_Replay;
with Ricemath_Helmholtz.Saturation_P_Auto;
with Saturation_Auto_Replay;
with Ricemath_Helmholtz.Water_Melting;
with Water_Melting_Replay;
with Double_Exp_Replay;
with Spinodal_Replay;
with Ricemath_Helmholtz.Water_Transport;
with Water_Transport_Replay;

procedure Test_Runner is
   use AUnit.Assertions;
   use Ricemath_Helmholtz;

   package Anc32 is new Ricemath_Helmholtz.Ancillary (Float);
   package Anc64 is new Ricemath_Helmholtz.Ancillary (Long_Float);
   package Replay32 is new Ancillary_Replay (Float, Anc32);
   package Replay64 is new Ancillary_Replay (Long_Float, Anc64);

   package Idl32 is new Ricemath_Helmholtz.Ideal (Float);
   package Idl64 is new Ricemath_Helmholtz.Ideal (Long_Float);
   package IR32 is new Ideal_Replay (Float, Idl32);
   package IR64 is new Ideal_Replay (Long_Float, Idl64);

   package Fl64 is new Ricemath_Helmholtz.Fluid (Long_Float);
   package Res64 is new Ricemath_Helmholtz.Residual (Long_Float, Fl64);
   package Fl32 is new Ricemath_Helmholtz.Fluid (Float);
   package Res32 is new Ricemath_Helmholtz.Residual (Float, Fl32);

   package Mod64 is new Ricemath_Helmholtz.Model (Long_Float, Fl64, Idl64);
   package Mod32 is new Ricemath_Helmholtz.Model (Float, Fl32, Idl32);
   package Den64 is new
     Ricemath_Helmholtz.Density (Long_Float, Fl64, Idl64, Mod64, Res64);
   package Den32 is new
     Ricemath_Helmholtz.Density (Float, Fl32, Idl32, Mod32, Res32);
   package Sat64 is new
     Ricemath_Helmholtz.Saturation_P (Long_Float, Fl64, Idl64, Mod64, Res64);
   package Sat32 is new
     Ricemath_Helmholtz.Saturation_P (Float, Fl32, Idl32, Mod32, Res32);
   package St64 is new
     Ricemath_Helmholtz.State (Long_Float, Fl64, Idl64, Mod64, Res64);
   package St32 is new
     Ricemath_Helmholtz.State (Float, Fl32, Idl32, Mod32, Res32);
   package Sa64 is new
     Ricemath_Helmholtz.Saturation
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Res64,
        St64);
   package Sa32 is new
     Ricemath_Helmholtz.Saturation (Float, Fl32, Idl32, Mod32, Res32, St32);
   package SR64 is new
     Solver_Replay (Long_Float, Fl64, Idl64, Mod64, Den64, Sat64, St64, Sa64);
   package SR32 is new
     Solver_Replay (Float, Fl32, Idl32, Mod32, Den32, Sat32, St32, Sa32);

   package Vir64 is new
     Ricemath_Helmholtz.Virial (Long_Float, Fl64, Idl64, Mod64, Res64);
   package Vir32 is new
     Ricemath_Helmholtz.Virial (Float, Fl32, Idl32, Mod32, Res32);
   package Fla64 is new
     Ricemath_Helmholtz.Flash
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Den64,
        Sat64,
        St64,
        Sa64);
   package Fla32 is new
     Ricemath_Helmholtz.Flash
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Den32,
        Sat32,
        St32,
        Sa32);
   package FR64 is new
     Flash_Replay (Long_Float, Fl64, Idl64, Mod64, Vir64, Fla64, SR64.Build);
   package FR32 is new
     Flash_Replay (Float, Fl32, Idl32, Mod32, Vir32, Fla32, SR32.Build);

   package Crit64 is new
     Ricemath_Helmholtz.Critical
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Res64,
        Anc64,
        Sa64);
   package Crit32 is new
     Ricemath_Helmholtz.Critical
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Res32,
        Anc32,
        Sa32);
   package CR64 is new
     Critical_Replay
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Res64,
        Anc64,
        Sa64,
        Crit64,
        SR64);
   package CR32 is new
     Critical_Replay
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Res32,
        Anc32,
        Sa32,
        Crit32,
        SR32);

   package Spa64 is new
     Ricemath_Helmholtz.Saturation_P_Auto
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Anc64,
        Sat64);
   package Spa32 is new
     Ricemath_Helmholtz.Saturation_P_Auto
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Anc32,
        Sat32);
   package SAR64 is new
     Saturation_Auto_Replay
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Anc64,
        Sat64,
        Spa64,
        SR64);
   package SAR32 is new
     Saturation_Auto_Replay
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Anc32,
        Sat32,
        Spa32,
        SR32);

   package Single is new Ricemath_Helmholtz.Results (Float);
   package Double is new Ricemath_Helmholtz.Results (Long_Float);
   package Ops32 is new Ricemath_Helmholtz.Float_Ops (Float);
   package Ops64 is new Ricemath_Helmholtz.Float_Ops (Long_Float);

   type Error_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Error_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Error_Case);

   procedure Test_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bound (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Residual (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The made-up fluid of the Rust doc example: alphar = 0.1 delta.
   Power_64 : aliased constant Fl64.Power_Array :=
     [(N => 0.1, D => 1, T => 0.0, L => 0, Gamma => 0.0)];
   Bad_64   : aliased constant Fl64.Power_Array :=
     [(N => 0.1, D => 0, T => 0.0, L => 0, Gamma => 0.0)];
   Power_32 : aliased constant Fl32.Power_Array :=
     [(N => 0.1, D => 1, T => 0.0, L => 0, Gamma => 0.0)];

   procedure Test_Residual (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64 : constant Fl64.Derivs_Result :=
        Res64.Alphar ((Power_64'Access, null, null), 2.0, 1.5);
      R32 : constant Fl32.Derivs_Result :=
        Res32.Alphar ((Power_32'Access, null, null), 2.0, 1.5);
      Bad : constant Fl64.Derivs_Result :=
        Res64.Alphar ((Bad_64'Access, null, null), 2.0, 1.5);
      Neg : constant Fl64.Derivs_Result :=
        Res64.Alphar ((Power_64'Access, null, null), -1.0, 1.5);
   begin
      Assert (R64.Ok, "f64 ok");
      Assert (abs (R64.Value.A - 0.2) < 1.0e-15, "f64 a");
      Assert (abs (R64.Value.A_D - 0.1) < 1.0e-15, "f64 a_d");
      Assert (R64.Value.A_DD = 0.0 and then R64.Value.A_T = 0.0, "f64 rest");
      Assert (R32.Ok and then abs (R32.Value.A - 0.2) < 1.0e-6, "f32");
      Assert
        (not Bad.Ok
         and then Bad.Failure.Kind = Invalid_Input
         and then Value (Bad.Failure.Name) = "d",
         "bad d names d");
      Assert
        (not Neg.Ok and then Value (Neg.Failure.Name) = "delta",
         "negative delta names delta");
   end Test_Residual;

   --  The row counts are those of the Go reader (comments and header out).
   procedure Test_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Dir : constant String := "tests/fixtures/";
   begin
      Assert
        (Natural (Fixture_Reader.Read (Dir & "values.tsv").Rows.Length) = 3390,
         "values.tsv rows");
      Assert
        (Natural (Fixture_Reader.Read (Dir & "values_f32.tsv").Rows.Length)
         = 3295,
         "values_f32.tsv rows");
      Assert
        (Natural (Fixture_Reader.Read (Dir & "cases.tsv").Rows.Length) = 43,
         "cases.tsv rows");
   end Test_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path   : constant String := "target/ada/bad_fixture.tsv";
      F      : Ada.Text_IO.File_Type;
      Raised : Boolean := False;
   begin
      Ada.Directories.Create_Path ("target/ada");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (F, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (F, "3");
      Ada.Text_IO.Close (F);
      begin
         declare
            Unused : constant Fixture_Reader.Table :=
              Fixture_Reader.Read (Path);
         begin
            null;
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Raised :=
              Ada.Strings.Fixed.Index
                (Ada.Exceptions.Exception_Message (E), "bad_fixture.tsv:4")
              > 0;
      end;
      Assert (Raised, "a bad row names its line");
      Ada.Directories.Delete_File (Path);
   end Test_Bad_Row;

   procedure Test_Bound (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V      : Long_Float;
      Absent : Boolean;

      function Within (Y, O, Scale, K, Eps : Long_Float) return Boolean
      renames Fixture_Reader.Within;
   begin
      Assert (Within (1.0, 1.0, 0.0, 16.0, 1.0E-16), "exact");
      Assert (not Within (1.0, 1.1, 0.0, 16.0, 1.0E-16), "zero");
      Assert (Within (1.0, 1.0 + 1.0E-15, 1.0, 16.0, 1.0E-16), "inside");
      Assert (not Within (1.0, 1.0 + 1.0E-14, 1.0, 16.0, 1.0E-16), "outside");
      Fixture_Reader.Parse ("-", V, Absent);
      Assert (Absent, "dash");
      Fixture_Reader.Parse ("-1.5e-3", V, Absent);
      Assert (not Absent and then V = -1.5E-3, "number");
   end Test_Bound;

   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Near (A, B, Tol : Long_Float) return Boolean
      is (abs (A - B) <= Tol * abs B);
   begin
      Assert (Near (Ops64.Exp (1.0), 2.718281828459045, 1.0E-15), "exp");
      Assert (Near (Ops64.Ln (10.0), 2.302585092994046, 1.0E-15), "ln");
      Assert
        (Near (Ops64.Exp_M1 (1.0E-10), 1.00000000005E-10, 1.0E-15),
         "expm1 small");
      Assert
        (Near (Ops64.Ln_1P (1.0E-10), 9.9999999995E-11, 1.0E-15),
         "ln1p small");
      Assert
        (Near (Ops64.Pow_F (2.0, 0.5), 1.4142135623730951, 1.0E-15), "pow");
      Assert
        (Ops64.Pow_F (0.0, 0.0) = 1.0 and then Ops64.Pow_F (0.0, 2.0) = 0.0,
         "pow zero");
      Assert (Ops64.Pow_F (-2.0, 3.0) = -8.0, "pow negative base");
      Assert
        (Ops64.Powi (3.0, 4) = 81.0 and then Ops64.Powi (0.0, 0) = 1.0,
         "powi");
      Assert (Ops64.Mul_Add (2.0, 3.0, 1.0) = 7.0, "mul_add");
      Assert (Ops64.Sqrt (2.0) = 1.4142135623730951, "sqrt");
      Assert
        (Ops64.Is_Finite (1.0)
         and then not Ops64.Is_Finite (Long_Float'Last * Ops64.Exp (1.0)),
         "finite");
      Assert
        (Ops32.Exp_M1 (1.0E-6) > 0.0 and then Ops32.Ln_1P (-1.0E-6) < 0.0,
         "Float small");
      Assert (abs (Ops32.Pow_F (2.0, 0.5) - 1.4142135) < 1.0E-6, "Float pow");
   end Test_Float_Ops;

   procedure Test_Ancillary (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Ancillary (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      Terms                : constant Anc64.Term_Array :=
        [(N => 1.5, T => 1.25), (N => -0.4, T => 2.5)];
      S                    : constant Anc64.Res.Result :=
        Anc64.Sum_Of_Powers (Terms, 4.0, 2.0, "p_crit", 4.0, False);
      Bad                  : constant Anc64.Res.Result :=
        Anc64.Ancillary_Pressure (Terms, 4.0, -1.0, 3.0);
      Dt                   : constant Anc64.Res.Result :=
        Anc64.Ancillary_Vapor_Density_Dt (Terms, 4.0, 2.0, 3.0);
   begin
      --  Port of sum_at_the_critical_temperature_is_zero.
      Assert (S.Ok and then S.Value = 0.0, "sum at t_crit");
      Assert
        (not Bad.Ok
         and then Message (Bad.Failure)
                  = "invalid input p_crit: must be finite and greater than 0",
         "error text");
      Assert (Dt.Ok and then Dt.Value < 0.0, "slope sign");
      Replay64.Run
        ("values.tsv", Long_Float'Model_Epsilon, Rows, Errors, Failed);
      Assert (Rows = 33 and then Errors = 9 and then Failed = 0, "f64 replay");
      Replay32.Run
        ("values_f32.tsv",
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert (Rows = 33 and then Errors = 9 and then Failed = 0, "f32 replay");
   end Test_Ancillary;

   procedure Test_Ideal (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Solvers (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_State (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Flash (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Critical (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Saturation_Auto
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Water_Melting (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Double_Exp (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Spinodal (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Water_Transport
     (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The made-up fluids of the doc examples of density_pt and saturation_p.
   procedure Test_Solvers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      Rep                  : constant Fl64.Power_Access :=
        new Fl64.Power_Array'[(0.1, 1, 0.0, 0, 0.0)];
      Poly                 : constant Fl64.Power_Access :=
        new Fl64.Power_Array'
          [(-1.0, 1, 1.0, 0, 0.0), (1.0 / 6.0, 2, 0.0, 0, 0.0)];
      Repulsive            : constant Mod64.Fluid_Model :=
        (1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         10.0,
         0.0,
         0.0,
         1.0,
         null,
         null,
         (Rep, null, null));
      Cubic                : constant Mod64.Fluid_Model :=
        (1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         1.0 / 3.0,
         1.0,
         4.0,
         0.0,
         0.0,
         1.5,
         null,
         null,
         (Poly, null, null));
      Rho                  : constant Den64.Res.Result :=
        Den64.Density_Pt (Repulsive, 10.0, 10.0, Den64.Root_Stable);
      Bad                  : constant Den64.Res.Result :=
        Den64.Density_Pt (Repulsive, 0.0, 10.0, Den64.Root_Stable);
      Sat                  : constant Sat64.Saturation :=
        Sat64.Saturation_P (Cubic, 0.1, 0.8, 2.5, 0.15);
      Bad_Sat              : constant Sat64.Saturation :=
        Sat64.Saturation_P (Cubic, 0.1, 1.0, 2.5, 0.15);
   begin
      --  Port of the doc example of density_pt.
      Assert (Rho.Ok and then Rho.Value > 0.9 and then Rho.Value < 1.0, "rho");
      Assert
        (not Bad.Ok
         and then Message (Bad.Failure)
                  = "invalid input p: must be finite and greater than 0",
         "p error");
      --  Port of the doc example of saturation_p.
      Assert
        (Sat.Ok
         and then Sat.T > 0.5
         and then Sat.T < 1.0
         and then Sat.Rho_L > Sat.Rho_V,
         "saturation example");
      Assert
        (not Bad_Sat.Ok and then Bad_Sat.Failure.Kind = Invalid_Input,
         "t0 error");
      SR64.Run
        ("values.tsv",
         "density_pt",
         Long_Float'Model_Epsilon,
         Rows,
         Errors,
         Failed);
      Assert
        (Rows = 90 and then Errors = 6 and then Failed = 0, "density f64");
      SR64.Run
        ("values.tsv",
         "saturation_p",
         Long_Float'Model_Epsilon,
         Rows,
         Errors,
         Failed);
      Assert (Rows = 28 and then Errors = 4 and then Failed = 0, "sat f64");
      SR32.Run
        ("values_f32.tsv",
         "density_pt",
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert
        (Rows = 90 and then Errors = 6 and then Failed = 0, "density f32");
      SR32.Run
        ("values_f32.tsv",
         "saturation_p",
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert (Rows = 28 and then Errors = 4 and then Failed = 0, "sat f32");
   end Test_Solvers;

   --  The made-up fluids of the doc examples of state and saturation_t.
   procedure Test_State (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      Rep                  : constant Fl64.Power_Access :=
        new Fl64.Power_Array'[(0.05, 1, 0.0, 0, 0.0)];
      Poly                 : constant Fl64.Power_Access :=
        new Fl64.Power_Array'
          [(-1.0, 1, 1.0, 0, 0.0), (1.0 / 6.0, 2, 0.0, 0, 0.0)];
      Gas                  : constant Mod64.Fluid_Model :=
        (300.0,
         1000.0,
         8.314,
         0.03,
         300.0,
         1.0E6,
         1000.0,
         4000.0,
         0.0,
         0.0,
         2.5,
         null,
         null,
         (Rep, null, null));
      Cub                  : constant Mod64.Fluid_Model :=
        (1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         1.0 / 3.0,
         1.0,
         4.0,
         0.0,
         0.0,
         1.5,
         null,
         null,
         (Poly, null, null));
      S                    : constant St64.State_Result :=
        St64.State_At (Gas, 450.0, 100.0);
      Bad                  : constant St64.State_Result :=
        St64.State_At (Gas, 450.0, 0.0);
      Dv                   : constant St64.Derived_Result :=
        St64.State_Derived (Gas, 450.0, 100.0);
      Sat                  : constant Sa64.Saturation_Result :=
        Sa64.Saturation_T (Cub, 0.9, 1.9, 0.3);
      Vap                  : constant Sa64.Vaporization_Result :=
        Sa64.Vaporization (Cub, 0.9, 1.9, 0.3);
      Slp                  : constant Sa64.Slopes_Result :=
        Sa64.Saturation_Slopes (Cub, 0.9, 1.9, 0.3);
      Hot                  : constant Sa64.Saturation_Result :=
        Sa64.Saturation_T (Cub, 1.0, 1.9, 0.3);
      F32                  : Natural;
   begin
      --  Port of the doc example of state.
      Assert
        (S.Ok
         and then S.Value.Cp > S.Value.Cv
         and then S.Value.Cp - S.Value.Cv < 2.0 * 8.314
         and then St64.To_Array (S.Value) (0) = S.Value.P
         and then St64.To_Array (S.Value) (12) = S.Value.Ln_Phi,
         "state example");
      Assert
        (not Bad.Ok
         and then Message (Bad.Failure)
                  = "invalid input rho: must be finite and greater than 0",
         "rho error");
      --  Port of the doc example of state_derived.
      Assert
        (Dv.Ok
         and then abs (450.0 * Dv.Value.Alpha_P - 1.0) < 1.0E-2
         and then Dv.Value.Gamma > 1.0,
         "derived example");
      --  Ports of the doc examples of saturation_t, vaporization and
      --  saturation_slopes.
      Assert
        (Sat.Ok
         and then Sat.Value.P > 0.0
         and then Sat.Value.Rho_L > Sat.Value.Rho_V
         and then Sat.Value.Rho_V > 0.0,
         "saturation_t example");
      Assert
        (Vap.Ok and then Vap.Value.Dh > 0.0 and then Vap.Value.Dp_Dt > 0.0,
         "vaporization example");
      Assert
        (Slp.Ok
         and then Slp.Value.Drho_L_Dt < 0.0
         and then Slp.Value.Drho_V_Dt > 0.0,
         "slopes example");
      Assert
        (not Hot.Ok
         and then Hot.Failure.Kind = Invalid_Input
         and then Value (Hot.Failure.Name) = "t",
         "t at t_crit");
      SR64.Run_State
        ("values.tsv",
         "state",
         Long_Float'Model_Epsilon,
         Rows,
         Errors,
         Failed);
      Assert
        (Rows = 940 and then Errors = 17 and then Failed = 0, "state f64");
      SR64.Run_State
        ("values.tsv",
         "saturation_t",
         Long_Float'Model_Epsilon,
         Rows,
         Errors,
         Failed);
      Assert (Rows = 36 and then Errors = 6 and then Failed = 0, "sat_t f64");
      SR32.Run_State
        ("values_f32.tsv",
         "state",
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      F32 := Rows;
      Assert (Errors = 17 and then Failed = 0, "state f32");
      SR32.Run_State
        ("values_f32.tsv",
         "saturation_t",
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert (Rows + F32 = 975 and then Failed = 0, "saturation_t f32");
   end Test_State;

   procedure Test_Ideal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      D                    : constant Idl64.Derivs_Result :=
        Idl64.Alpha0 (0.0, 0.0, 2.5, [], [], 1.0, 1.0);
      Far                  : constant Idl64.Derivs_Result :=
        Idl64.Alpha0 (0.0, 0.0, 0.0, [], [(1.0, 1.0)], 1.0, 2000.0);
      Near                 : constant Idl64.Derivs_Result :=
        Idl64.Alpha0 (0.0, 0.0, 0.0, [], [(1.0, 1.0)], 1.0, 1.0E-12);
   begin
      --  Port of the doc example of alpha0.
      Assert
        (D.Ok
         and then D.Value.A = 0.0
         and then D.Value.A_T = 2.5
         and then D.Value.A_DD = -1.0,
         "alpha0 example");
      --  Port of planck_einstein_limits.
      Assert
        (Far.Ok
         and then abs Far.Value.A <= Long_Float'Model_Small
         and then abs Far.Value.A_TT <= Long_Float'Model_Small,
         "large x");
      Assert
        (Near.Ok and then abs (Near.Value.A - Ops64.Ln (1.0E-12)) < 1.0E-11,
         "small x");
      IR64.Run
        ("values.tsv", False, Long_Float'Model_Epsilon, Rows, Errors, Failed);
      Assert (Rows = 456 and then Failed = 0, "alpha0 f64 replay");
      IR32.Run
        ("values_f32.tsv",
         False,
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert (Failed = 0, "alpha0 f32 replay");
      IR64.Run
        ("sinh_cosh.tsv",
         True,
         Long_Float'Model_Epsilon,
         Rows,
         Errors,
         Failed);
      Assert (Rows = 36 and then Errors = 6 and then Failed = 0, "sinh f64");
      IR32.Run
        ("sinh_cosh_f32.tsv",
         True,
         Long_Float (Float'Model_Epsilon),
         Rows,
         Errors,
         Failed);
      Assert (Rows = 36 and then Errors = 6 and then Failed = 0, "sinh f32");
   end Test_Ideal;

   --  The gate runs the tests from the repository root.
   Cargo_Toml : constant String := "Cargo.toml";
   Error_Rs   : constant String := "src/error.rs";

   function File_Has (Path, Needle : String) return Boolean;
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Results (T : in out AUnit.Test_Cases.Test_Case'Class);

   function File_Has (Path, Needle : String) return Boolean is
      F     : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Found and then not Ada.Text_IO.End_Of_File (F) loop
         Found :=
           Ada.Strings.Fixed.Index (Ada.Text_IO.Get_Line (F), Needle) > 0;
      end loop;
      Ada.Text_IO.Close (F);
      return Found;
   end File_Has;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (File_Has (Cargo_Toml, "version = """ & Version & """"),
         "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("delta", "must be finite"))
         = "invalid input delta: must be finite",
         "invalid input text");
      Assert
        (Message (No_Value_Error ("unstable")) = "no value: unstable",
         "no value text");
      Assert
        (Message (No_Convergence_Error ("density solve"))
         = "no convergence: density solve",
         "no convergence text");
      --  The format strings are the ones of the Rust Display impl.
      Assert
        (File_Has (Error_Rs, """invalid input {name}: {reason}""")
         and then File_Has (Error_Rs, """no value: {reason}""")
         and then File_Has (Error_Rs, """no convergence: {reason}"""),
         "Rust Display texts changed");
   end Test_Texts;

   procedure Test_Results (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : constant Single.Result := Single.Success (1.5);
      D : constant Double.Result := Double.Success (2.5);
      F : constant Double.Result := Double.Failed (No_Value_Error ("x"));
   begin
      Assert (S.Ok and then S.Value = 1.5, "Float success");
      Assert (D.Ok and then D.Value = 2.5, "Long_Float success");
      Assert
        (not F.Ok and then Message (F.Failure) = "no value: x", "failure");
   end Test_Results;

   overriding
   function Name (T : Error_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Errors, version and results");
   end Name;

   --  The replay of virial_b, virial_c, boyle_temperature and flash_pt in
   --  f64 and f32, and ports of the Rust tests of flash and virial.
   --  A product at run time, so that the overflow is not a static error.
   function Twice (X : Long_Float) return Long_Float
   is (X * (Long_Float (Version'Length) / 2.5 + 0.8));

   function Twice32 (X : Float) return Float
   is (X * (Float (Version'Length) / 2.5 + 0.8));

   procedure Test_Flash (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      Poly                 : constant Fl64.Power_Access :=
        new Fl64.Power_Array'
          [(-1.0, 1, 1.0, 0, 0.0), (1.0 / 6.0, 2, 0.0, 0, 0.0)];
      Cub                  : constant Mod64.Fluid_Model :=
        (1.0,
         1.0,
         1.0,
         1.0,
         1.0,
         1.0 / 3.0,
         1.0,
         4.0,
         0.0,
         0.0,
         1.5,
         null,
         null,
         (Poly, null, null));
      Inf                  : constant Long_Float := Twice (Long_Float'Last);
      Tq                   : constant Fla64.Quality_Result :=
        Fla64.Flash_Tq (Cub, 0.9, 0.5, 1.9, 0.3);
      Bad_Q                : constant Fla64.Quality_Result :=
        Fla64.Flash_Tq (Cub, 0.9, 1.5, 1.9, 0.3);
      Trho                 : constant Fla64.Density_Result :=
        Fla64.Flash_Trho (Cub, 0.9, 1.0, 1.9, 0.3);
      Hot                  : constant Fla64.Density_Result :=
        Fla64.Flash_Trho (Cub, 1.5, 1.0, 1.9, 0.3);
      Bad_Rho              : constant Fla64.Density_Result :=
        Fla64.Flash_Trho (Cub, 0.9, 1.0, 0.3, 1.9);
      Ph                   : constant Fla64.Px_Result :=
        Fla64.Flash_Ph (Cub, 0.1, 0.0, 0.5, 0.0);
   begin
      for K in 1 .. 4 loop
         declare
            Name : constant String :=
              (case K is
                 when 1      => "virial_b",
                 when 2      => "virial_c",
                 when 3      => "boyle_temperature",
                 when others => "flash_pt");
         begin
            FR64.Run
              ("values.tsv",
               Name,
               Long_Float'Model_Epsilon,
               Rows,
               Errors,
               Failed);
            Assert (Failed = 0 and then Rows > 0, Name & " f64");
            if K = 4 then
               Assert (Rows = 212 and then Errors = 2, "flash_pt f64 rows");
            end if;
            FR32.Run
              ("values_f32.tsv",
               Name,
               Long_Float (Float'Model_Epsilon),
               Rows,
               Errors,
               Failed);
            Assert (Failed = 0 and then Rows > 0, Name & " f32");
         end;
      end loop;
      --  Port of a_non_finite_coefficient_is_no_value.
      Assert
        (not Vir64.Finite_Value (Inf).Ok
         and then not Vir64.Finite_Value (Inf - Inf).Ok
         and then Vir64.Finite_Value (-0.0).Ok
         and then not Vir32.Finite_Value (Twice32 (Float'Last)).Ok,
         "non finite coefficient");
      --  Flash on the made-up cubic fluid.
      Assert
        (Tq.Ok
         and then Tq.Value.Rho_L > Tq.Value.Rho
         and then Tq.Value.Rho > Tq.Value.Rho_V
         and then Tq.Value.H > 0.0 - abs Tq.Value.H,
         "flash_tq example");
      Assert
        (not Bad_Q.Ok and then Value (Bad_Q.Failure.Name) = "quality",
         "quality error");
      Assert
        (Trho.Ok
         and then Trho.Value.Two_Phase
         and then Trho.Value.Quality > 0.0
         and then Trho.Value.Quality < 1.0,
         "flash_trho two phases");
      Assert (Hot.Ok and then not Hot.Value.Two_Phase, "flash_trho hot");
      Assert
        (not Bad_Rho.Ok and then Value (Bad_Rho.Failure.Name) = "rho_v0",
         "rho_v0 error");
      Assert
        (not Ph.Ok and then Value (Ph.Failure.Name) = "t_hi",
         "flash_ph t_hi error");
   end Test_Flash;

   --  Given tests/data/critical_point.tsv, when the Ada critical functions
   --  run, then they agree with the Rust bounds (critical_replay.adb, Run).
   procedure Test_Critical (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      C64, S64, A64, F64 : Natural;
      C32, S32, A32, F32 : Natural;
   begin
      CR64.Run (1.0e-9, C64, S64, A64, F64);
      CR32.Run (2.0e-2, C32, S32, A32, F32);
      Assert
        (C64 >= 4 and then S64 >= 18 and then A64 > 0 and then F64 = 0,
         "critical f64");
      Assert
        (C32 >= 4 and then S32 >= 18 and then A32 > 0 and then F32 = 0,
         "critical f32");
   end Test_Critical;

   --  Given the rows of tests/data/saturation_auto*.tsv, when
   --  Ancillary_Temperature and Saturation_P_From_Ancillary run, then the
   --  values are inside the row bounds and the error rows give their error.
   procedure Test_Saturation_Auto (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      R64, E64, F64, R32, E32, F32 : Natural;
      Terms                        : constant Anc64.Term_Array :=
        [(N => -4.0, T => 1.0)];
      Low                          : constant Anc64.Res.Result :=
        Anc64.Ancillary_Temperature (Terms, 400.0, 1.0e6, 500.0, 1.0e5);
   begin
      SAR64.Run ("tests/data/saturation_auto.tsv", R64, E64, F64);
      SAR32.Run ("tests/data/saturation_auto_f32.tsv", R32, E32, F32);
      Assert (R64 = 72 and then E64 = 16 and then F64 = 0, "auto f64");
      Assert (R32 = 72 and then E32 = 16 and then F32 = 0, "auto f32");
      Assert
        (not Low.Ok and then Low.Failure.Kind = Invalid_Input,
         "t_min above t_crit");
   end Test_Saturation_Auto;

   package Wm32 is new Ricemath_Helmholtz.Water_Melting (Float);
   package Wm64 is new Ricemath_Helmholtz.Water_Melting (Long_Float);
   package Wm_Replay32 is new Water_Melting_Replay (Float, Wm32);
   package Wm_Replay64 is new Water_Melting_Replay (Long_Float, Wm64);

   --  Given the rows of tests/data/water_melting.tsv, when each function
   --  runs for Float and Long_Float, then the values are inside the row
   --  tolerance and the invalid temperatures give Invalid_Input named t.
   procedure Test_Water_Melting (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Rows, Errors, Failed : Natural;
      Bad_Ice              : constant Wm64.Res.Result :=
        Wm64.Melting_Pressure (Wm64.III, 300.0);
   begin
      Wm_Replay64.Run (6, Rows, Errors, Failed);
      Assert (Rows > 70 and then Errors > 0 and then Failed = 0, "f64 water");
      Wm_Replay32.Run (7, Rows, Errors, Failed);
      Assert (Rows > 40 and then Errors > 0 and then Failed = 0, "f32 water");
      Assert
        (not Bad_Ice.Ok and then Bad_Ice.Failure.Kind = Invalid_Input,
         "ice III at 300 K");
      Assert
        (Wm64.Melting_Range (Wm64.Ih).Lo = 251.165
         and then Wm64.Melting_Range (Wm64.VII).Hi = 715.0,
         "range ends");
   end Test_Water_Melting;

   package De_Replay64 is new Double_Exp_Replay (Long_Float, Fl64, Res64);
   package De_Replay32 is new Double_Exp_Replay (Float, Fl32, Res32);

   --  Given the rows of tests/data/double_exp.tsv and double_exp_f32.tsv,
   --  when Double_Exp_Terms runs, then the values are inside the row bound
   --  and each bad term field gives Invalid_Input with its name.
   procedure Test_Double_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values, Errors, Failed : Natural;
   begin
      De_Replay64.Run ("tests/data/double_exp.tsv", Values, Errors, Failed);
      Assert
        (Values = 72 and then Errors = 6 and then Failed = 0,
         "f64 double exp");
      De_Replay32.Run
        ("tests/data/double_exp_f32.tsv", Values, Errors, Failed);
      Assert
        (Values = 72 and then Errors = 6 and then Failed = 0,
         "f32 double exp");
   end Test_Double_Exp;

   package Sp_Replay64 is new
     Spinodal_Replay
       (Long_Float,
        Fl64,
        Idl64,
        Mod64,
        Res64,
        Anc64,
        Sa64,
        Crit64,
        SR64);
   package Sp_Replay32 is new
     Spinodal_Replay
       (Float,
        Fl32,
        Idl32,
        Mod32,
        Res32,
        Anc32,
        Sa32,
        Crit32,
        SR32);

   --  Given the rows of tests/data/critical.tsv and critical_f32.tsv, when
   --  Spinodal_Densities runs, then the values are inside the row bound and
   --  the error rows give the named error.
   procedure Test_Spinodal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values, Errors, Failed : Natural;
   begin
      Sp_Replay64.Run ("tests/data/critical.tsv", Values, Errors, Failed);
      Assert
        (Values = 32 and then Errors = 4 and then Failed = 0, "f64 spinodal");
      Sp_Replay32.Run ("tests/data/critical_f32.tsv", Values, Errors, Failed);
      Assert
        (Values = 32 and then Errors = 4 and then Failed = 0, "f32 spinodal");
   end Test_Spinodal;

   package Wt32 is new Ricemath_Helmholtz.Water_Transport (Float);
   package Wt64 is new Ricemath_Helmholtz.Water_Transport (Long_Float);
   package Wt_Replay32 is new Water_Transport_Replay (Float, Wt32);
   package Wt_Replay64 is new Water_Transport_Replay (Long_Float, Wt64);

   --  Given the rows of tests/data/water_viscosity.tsv and
   --  water_conductivity.tsv, when each function runs, then the values are
   --  inside the row bound and bad inputs name the field.
   procedure Test_Water_Transport (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Rows, Failed : Natural;
   begin
      Wt_Replay64.Run (8, 11, Rows, Failed);
      Assert (Rows > 60 and then Failed = 0, "f64 water transport");
      Wt_Replay32.Run (9, 12, Rows, Failed);
      Assert (Rows > 60 and then Failed = 0, "f32 water transport");
   end Test_Water_Transport;

   overriding
   procedure Register_Tests (T : in out Error_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Results'Unrestricted_Access,
         "Results for Float and Long_Float");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Rows'Unrestricted_Access, "Fixture row counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "Bad row names its line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bound'Unrestricted_Access, "Replay bound and numbers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Float_Ops'Unrestricted_Access, "Float helpers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Ancillary'Unrestricted_Access, "Ancillary replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Ideal'Unrestricted_Access, "Ideal replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Residual'Unrestricted_Access, "Residual alphar");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Solvers'Unrestricted_Access, "Density and saturation_p");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_State'Unrestricted_Access, "State and saturation_t");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Flash'Unrestricted_Access, "Flash and virial");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Critical'Unrestricted_Access,
         "Critical point and auto starts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Saturation_Auto'Unrestricted_Access,
         "Saturation at p with ancillary starts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Water_Melting'Unrestricted_Access, "Water melting replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Double_Exp'Unrestricted_Access, "Double exp replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Spinodal'Unrestricted_Access, "Spinodal replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Water_Transport'Unrestricted_Access,
         "Water transport replay");
   end Register_Tests;

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Error_Case;

   --  Callbacks and suite objects outlive the synchronous runner.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test
        (Result'Unchecked_Access, Cases'Unchecked_Access);
      return Result'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
