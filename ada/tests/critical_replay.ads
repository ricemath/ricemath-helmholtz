--  Replay of tests/data/critical_point.tsv for the Ada critical-point port.
--  Given those rows, when the three functions run, then the values agree
--  with the reference within the Rust bounds (this file, Run).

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
   with package C is new
     Ricemath_Helmholtz.Critical (Real, F, I, M, R, A, SA);
   with package SR is new Solver_Replay (Real, F, I, M, others => <>);
package Critical_Replay is

   --  Tolerance is the relative bound |y/o - 1|. Critical_Rows counts
   --  critical_point outputs (at least 4). Spinodal_Rows counts
   --  saturation_t_from_spinodal outputs (at least 18). Ancillary_Rows
   --  counts the ancillary outputs that converge (more than 0). Failed
   --  counts a missed bound, a refused call, or a bad-input check.
   procedure Run
     (Tolerance      : Long_Float;
      Critical_Rows  : out Natural;
      Spinodal_Rows  : out Natural;
      Ancillary_Rows : out Natural;
      Failed         : out Natural);

end Critical_Replay;
