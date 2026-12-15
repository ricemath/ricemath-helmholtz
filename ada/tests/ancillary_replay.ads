--  Test code: the replay of the ancillary fixture rows of tests/fixtures/.

with Ricemath_Helmholtz.Ancillary;

generic
   type Real is digits <>;
   with package A is new Ricemath_Helmholtz.Ancillary (Real);
package Ancillary_Replay is

   --  Replays the three fixture functions of File (values.tsv or
   --  values_f32.tsv). A row passes when |y - o| <= k * Eps * scale; an
   --  error row passes when the error kind and the input name agree.
   --  Failed counts the rows that do not pass.
   procedure Run
     (File   : String;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Ancillary_Replay;
