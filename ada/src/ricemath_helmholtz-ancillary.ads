--  Ancillary equations of src/ancillary.rs: the vapor pressure and the
--  saturated densities as sums of powers of theta = (t_crit - t) / t_crit.
--  T and T_Crit are in K, P_Crit in Pa, Rho_Crit in mol/m^3.
--  Errors, in this order: each term (N finite, then T finite and > 0),
--  T_Crit, P_Crit or Rho_Crit (finite, > 0), T (finite, > 0, <= T_Crit).
--  A result that is not finite is No_Value.

with Ricemath_Helmholtz.Measures;

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Ancillary with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   package Res is new Ricemath_Helmholtz.Results (Real);
   package Meas is new Ricemath_Helmholtz.Measures (Real);

   --  One term n * theta^t; the exponent T is not a temperature.
   type Term is record
      N : Real;
      T : Real;
   end record;

   type Term_Array is array (Positive range <>) of Term;

   --  p = p_crit * exp (t_crit / t * s), s = sum n theta^t, in Pa.
   function Ancillary_Pressure
     (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result;

   --  The T with Ancillary_Pressure (T) = P, by bisection on [T_Min, T_Crit]
   --  (200 halvings at most), in K. The fit must increase on that range.
   --  Errors after those of Ancillary_Pressure at T_Crit: T_Min (finite, > 0,
   --  < T_Crit), P (finite, > 0, < P_Crit); No_Value when P is below the fit
   --  at T_Min; No_Convergence after 200 halvings. From saturation_p.rs.
   function Ancillary_Temperature
     (Terms : Term_Array; T_Crit, P_Crit, T_Min, P : Real) return Res.Result;

   --  rho_l = rho_crit * (1 + s), in mol/m^3.
   function Ancillary_Liquid_Density
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result;

   --  rho_v = rho_crit * exp (s), in mol/m^3.
   function Ancillary_Vapor_Density
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result;

   --  Surface tension s, in N/m.
   function Surface_Tension
     (Terms : Term_Array; T_Crit, T : Real) return Res.Result;

   --  d s / d t = -s1 / t_crit, s1 = sum n t theta^(t - 1), in N/(m K).
   function Surface_Tension_Dt
     (Terms : Term_Array; T_Crit, T : Real) return Res.Result;

   --  dp/dt = p * (t_crit / t) * (-s1 / t_crit - s / t), in Pa/K.
   function Ancillary_Pressure_Dt
     (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result;

   --  d rho_l / dt = -rho_crit * s1 / t_crit, in mol/(m^3 K).
   function Ancillary_Liquid_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result;

   --  d rho_v / dt = -rho_crit * exp (s) * s1 / t_crit, in mol/(m^3 K).
   function Ancillary_Vapor_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result;

   --  Same-name overloads with a measured temperature T. The value has the
   --  bits of the plain call; Std_Dev, Gradient (d/dt) and Info (the note:
   --  near_limit: t when t +- 2 Std_Dev leaves 0 < t <= t_crit) are added.
   --  A Std_Dev that is negative, infinite or NaN fails with name std_dev.

   function Ancillary_Pressure
     (Terms : Term_Array; T_Crit, P_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Ancillary_Pressure_Dt
     (Terms : Term_Array; T_Crit, P_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Ancillary_Liquid_Density
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Ancillary_Liquid_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Ancillary_Vapor_Density
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Ancillary_Vapor_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Surface_Tension
     (Terms : Term_Array; T_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Surface_Tension_Dt
     (Terms : Term_Array; T_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   --  The shared sum of the Rust sum_of_powers: s, or s1 when Derivative.
   function Sum_Of_Powers
     (Terms      : Term_Array;
      T_Crit     : Real;
      X_Crit     : Real;
      X_Name     : String;
      T          : Real;
      Derivative : Boolean) return Res.Result
   with Pre => X_Name'First = 1 and then X_Name'Length <= Max_Text;

end Ricemath_Helmholtz.Ancillary;
