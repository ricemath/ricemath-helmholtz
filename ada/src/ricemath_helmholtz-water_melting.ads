--  Melting pressure of ice Ih, III, V, VI and VII and sublimation pressure
--  of ice Ih for ordinary water, from src/water_melting.rs (IAPWS
--  R14-08(2011), Eq. (1) to (6)). T in K, pressures in Pa.
--  Errors of Melting_Pressure and Sublimation_Pressure: Invalid_Input named
--  t when t is not finite or is outside the range; No_Value when the
--  pressure is not finite.

with Ricemath_Helmholtz.Measures;

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Water_Melting with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   package Res is new Ricemath_Helmholtz.Results (Real);
   package Meas is new Ricemath_Helmholtz.Measures (Real);

   type Ice_Form is (Ih, III, V, VI, VII);

   type Range_Values is record
      Lo, Hi : Real;
   end record;

   --  The lowest and highest temperature (K) of the melting curve, ends
   --  included. The high end of ice VII is the highest measured value.
   function Melting_Range (Ice : Ice_Form) return Range_Values;

   --  Eq. (1) to (5). T must be inside Melting_Range (Ice).
   function Melting_Pressure (Ice : Ice_Form; T : Real) return Res.Result;

   --  Eq. (6). T must be from 50 K to 273.16 K.
   function Sublimation_Pressure (T : Real) return Res.Result;

   --  Same-name overloads with a measured temperature T. The value has the
   --  bits of the plain call; Std_Dev, Gradient (d/dt, exact chain rule) and
   --  Info are added. Near_limit: t when t +- 2 Std_Dev leaves the range. The
   --  ice form stays plain, so no corner of two curves lies in one call.
   --  A Std_Dev that is negative, infinite or NaN fails with name std_dev.
   function Melting_Pressure
     (Ice : Ice_Form; T : Meas.Measured) return Meas.Uncertain;

   function Sublimation_Pressure (T : Meas.Measured) return Meas.Uncertain;

end Ricemath_Helmholtz.Water_Melting;
