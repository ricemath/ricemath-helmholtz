--  Test code: the replay of tests/data/water_viscosity.tsv and
--  tests/data/water_conductivity.tsv, and the bad-input checks.

with Ricemath_Helmholtz.Water_Transport;

generic
   type Real is digits <>;
   with package W is new Ricemath_Helmholtz.Water_Transport (Real);
package Water_Transport_Replay is

   --  Viscosity_Col and Conductivity_Col are the columns of the relative
   --  bound (f64 or f32). Rows counts the rows that were run; Failed
   --  counts a value outside the bound and a bad input that is not
   --  refused with the right field name.
   procedure Run
     (Viscosity_Col    : Positive;
      Conductivity_Col : Positive;
      Rows             : out Natural;
      Failed           : out Natural);

end Water_Transport_Replay;
