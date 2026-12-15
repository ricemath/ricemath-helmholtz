with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Helmholtz;

procedure Test_Runner is
   use AUnit.Assertions;
   use Ricemath_Helmholtz;

   package Single is new Ricemath_Helmholtz.Results (Float);
   package Double is new Ricemath_Helmholtz.Results (Long_Float);

   type Error_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Error_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Error_Case);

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
