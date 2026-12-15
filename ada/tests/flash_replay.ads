--  Test code: the replay of the virial_b, virial_c, boyle_temperature and
--  flash_pt fixture rows.

with Fixture_Reader;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Virial;
with Ricemath_Helmholtz.Flash;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package V is new
     Ricemath_Helmholtz.Virial (Real, F, I, M, others => <>);
   with package FL is new
     Ricemath_Helmholtz.Flash (Real, F, I, M, others => <>);
   with
     function Build
       (Cases : Fixture_Reader.Table; Code : String) return M.Fluid_Model;
package Flash_Replay is

   --  The value of a numeric fixture field.
   function Number (Field : String) return Long_Float;

   --  The output of a flash_pt row: 0 rho, 1 phase, 2 .. 14 the state.
   function Pt_Output (V : FL.Pt_Values; K : Natural) return Real;

   --  Replays the rows of tests/fixtures/File whose function is Name. A
   --  value row passes when |y - o| <= k * Eps * scale; an error row passes
   --  when the error kind and the input name agree.
   procedure Run
     (File   : String;
      Name   : String;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Flash_Replay;
