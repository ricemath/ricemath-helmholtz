--  Test code: the replay of tests/data/double_exp.tsv (Float: the _f32 file).

with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Residual;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
package Double_Exp_Replay is

   --  Replays the rows of Path. A value row passes when |y - o| <= k eps
   --  scale; an error row passes when the error is Invalid_Input and
   --  names the field of the row. Failed counts the rows that do not pass.
   procedure Run
     (Path   : String;
      Values : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Double_Exp_Replay;
