--  Test code: the replay of tests/data/water_melting.tsv.

with Ricemath_Helmholtz.Water_Melting;

generic
   type Real is digits <>;
   with package W is new Ricemath_Helmholtz.Water_Melting (Real);
package Water_Melting_Replay is

   --  Replays the rows of the file. Tol_Column is 6 for Long_Float and 7
   --  for Float. A row passes when |y - o| <= tol * o (1e-6 * o for
   --  melting_range); an error row passes when the error is Invalid_Input
   --  named t. Rows with o < 1e-30 in Float, and melting pressure rows
   --  with tol > 0.05, are skipped as in tests/water_melting.rs.
   --  Failed counts the rows that do not pass.
   procedure Run
     (Tol_Column : Positive;
      Rows       : out Natural;
      Errors     : out Natural;
      Failed     : out Natural);

end Water_Melting_Replay;
