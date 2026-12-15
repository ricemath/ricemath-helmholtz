--  Test code: the replay of the alpha0 and sinh_cosh_terms fixture rows.

with Ricemath_Helmholtz.Ideal;

generic
   type Real is digits <>;
   with package I is new Ricemath_Helmholtz.Ideal (Real);
package Ideal_Replay is

   --  Replays the alpha0 rows of tests/fixtures/File, or the rows of
   --  tests/data/File when Sinh is True. A value row passes when
   --  |y - o| <= k * Eps * scale; an error row passes when the error kind
   --  and the input name agree. Failed counts the rows that do not pass.
   procedure Run
     (File   : String;
      Sinh   : Boolean;
      Eps    : Long_Float;
      Rows   : out Natural;
      Errors : out Natural;
      Failed : out Natural);

end Ideal_Replay;
