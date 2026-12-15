p = 'ada/tests/ideal_replay.adb'
s = open(p).read()
s = s.replace("""                    Row (8), Natural (Number (Row (7))) * 2 + 0 * Boolean'Pos (Bad),
""", """                    Row (8), Slot (Natural (Number (Row (7)))),
""")
s = s.replace("""               Bad  : Boolean;
            begin
               Sets (Row (2), S, C, Bad);""", """            begin
               Sets (Row (2), S, C);""")
s = s.replace("(Code : String; S, C : out I.Planck_Array; Bad : out Boolean)", "(Code : String; S, C : out I.Planck_Array)")
s = s.replace("      Bad := False;\n", "")
s = s.replace("   function Pick (D", """   --  Output 0, 1, 2 of a sinh row is a, a_t, a_tt of Derivs.
   function Slot (Out_Index : Natural) return Natural
   is (case Out_Index is when 0 => 0, when 1 => 2, when others => 5);

   function Pick (D""")
open(p, 'w').write(s)
p = 'ada/tests/test_runner.adb'
s = open(p).read()
s = s.replace("with Ancillary_Replay;", "with Ancillary_Replay;\nwith Ricemath_Helmholtz.Ideal;\nwith Ideal_Replay;")
s = s.replace("   package Single is", """   package Idl32 is new Ricemath_Helmholtz.Ideal (Float);
   package Idl64 is new Ricemath_Helmholtz.Ideal (Long_Float);
   package IR32 is new Ideal_Replay (Float, Idl32);
   package IR64 is new Ideal_Replay (Long_Float, Idl64);

   package Single is""", 1)
s = s.replace("   --  The gate runs the tests from the repository root.", """   procedure Test_Ideal (T : in out AUnit.Test_Cases.Test_Case'Class);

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
        (D.Ok and then D.Value.A = 0.0 and then D.Value.A_T = 2.5
         and then D.Value.A_DD = -1.0,
         "alpha0 example");
      --  Port of planck_einstein_limits.
      Assert
        (Far.Ok and then abs Far.Value.A <= Long_Float'Model_Small
         and then abs Far.Value.A_TT <= Long_Float'Model_Small,
         "large x");
      Assert
        (Near.Ok and then abs (Near.Value.A - Ops64.Ln (1.0E-12)) < 1.0E-11,
         "small x");
      IR64.Run ("values.tsv", False, Long_Float'Epsilon, Rows, Errors, Failed);
      Assert (Rows = 456 and then Failed = 0, "alpha0 f64 replay");
      IR32.Run
        ("values_f32.tsv", False, Long_Float (Float'Epsilon), Rows, Errors,
         Failed);
      Assert (Failed = 0, "alpha0 f32 replay");
      IR64.Run ("sinh_cosh.tsv", True, Long_Float'Epsilon, Rows, Errors, Failed);
      Assert (Rows = 36 and then Errors = 6 and then Failed = 0, "sinh f64");
      IR32.Run
        ("sinh_cosh_f32.tsv", True, Long_Float (Float'Epsilon), Rows, Errors,
         Failed);
      Assert (Rows = 36 and then Errors = 6 and then Failed = 0, "sinh f32");
   end Test_Ideal;

   --  The gate runs the tests from the repository root.""", 1)
s = s.replace("""        (T, Test_Ancillary'Unrestricted_Access, "Ancillary replay");""", """        (T, Test_Ancillary'Unrestricted_Access, "Ancillary replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Ideal'Unrestricted_Access, "Ideal replay");""")
open(p, 'w').write(s)
