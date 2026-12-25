--  Test code: the replay of tests/data/critical.tsv (Float: the _f32 file).

with Ricemath_Helmholtz.Ancillary;
with Ricemath_Helmholtz.Critical;
with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Model;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Saturation;
with Solver_Replay;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package M is new Ricemath_Helmholtz.Model (Real, F, I);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
   with package A is new Ricemath_Helmholtz.Ancillary (Real);
   with package SA is new
     Ricemath_Helmholtz.Saturation (Real, F, I, M, others => <>);
   with package C is new Ricemath_Helmholtz.Critical (Real, F, I, M, R, A, SA);
   with package SR is new Solver_Replay (Real, F, I, M, others => <>);
package Spinodal_Replay is

   --  A value row passes when |y - o| <= k eps scale; an error row passes
   --  when the error has the kind and the field name of the row. Failed
   --  counts the rows that do not pass.
   procedure Run
     (Path   : String;
      Values : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Spinodal_Replay;
