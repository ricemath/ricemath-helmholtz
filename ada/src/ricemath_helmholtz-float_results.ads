with Ricemath_Helmholtz.Results;

--  The instances for the two float types.
package Ricemath_Helmholtz.Float_Results
  with SPARK_Mode => Off
  --  Off: instances of a generic with float arithmetic.
is
   package Single is new Ricemath_Helmholtz.Results (Float);
   package Double is new Ricemath_Helmholtz.Results (Long_Float);
end Ricemath_Helmholtz.Float_Results;
