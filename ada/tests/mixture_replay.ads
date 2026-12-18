with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Residual;
with Ricemath_Helmholtz.Mixture;

--  Replays tests/data/mixture.tsv and tests/data/departure.tsv (made by the
--  Rust oracle scripts) on the Ada mixture package, with the cases of
--  go/mixture_test.go. A value agrees within 64 epsilon of its type.

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
   with package M is new Ricemath_Helmholtz.Mixture (Real, F, I, R);
package Mixture_Replay is

   --  Rows is the count of fixture values compared, Failed those that differ
   --  or whose call failed. Bad counts the bad-input checks that failed.
   procedure Run (Rows, Failed, Bad : out Natural);

end Mixture_Replay;
