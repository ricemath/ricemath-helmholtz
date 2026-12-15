--  Test code: the replay of the density_pt and saturation_p fixture rows.

with Ricemath_Helmholtz.Density;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Saturation;
with Ricemath_Helmholtz.Saturation_P;
with Ricemath_Helmholtz.State;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package D is new
     Ricemath_Helmholtz.Density (Real, F, I, M, others => <>);
   with package S is new
     Ricemath_Helmholtz.Saturation_P (Real, F, I, M, others => <>);
   with package ST is new
     Ricemath_Helmholtz.State (Real, F, I, M, others => <>);
   with package SA is new
     Ricemath_Helmholtz.Saturation (Real, F, I, M, others => <>);
package Solver_Replay is

   --  The same for the rows "state" and "saturation_t".
   procedure Run_State
     (File   : String;
      Name   : String;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural);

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

end Solver_Replay;
