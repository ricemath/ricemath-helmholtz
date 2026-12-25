--  Replay of tests/data/saturation_auto.tsv (Long_Float) and
--  tests/data/saturation_auto_f32.tsv (Float) for Ancillary_Temperature and
--  Saturation_P_From_Ancillary. Given a row, when the function runs, then
--  the value is inside |y - o| <= k eps scale of the row, or the error has
--  the kind and the name of the row.

with Ricemath_Helmholtz.Ancillary;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Saturation_P;
with Ricemath_Helmholtz.Saturation_P_Auto;
with Solver_Replay;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package A is new Ricemath_Helmholtz.Ancillary (Real);
   with package SP is new
     Ricemath_Helmholtz.Saturation_P (Real, F, I, M, others => <>);
   with package SPA is new
     Ricemath_Helmholtz.Saturation_P_Auto (Real, F, I, M, A, SP);
   with package SR is new Solver_Replay (Real, F, I, M, others => <>);
package Saturation_Auto_Replay is

   --  Path is the .tsv file. Rows counts the rows run, Errors the rows that
   --  expect an error, Failed the rows that miss the bound or the error.
   procedure Run
     (Path   : String;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Saturation_Auto_Replay;
