with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Water_Melting is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   T_Triple : constant := 273.16;
   P_Triple : constant := 611.657;

   function Melting_Range (Ice : Ice_Form) return Range_Values
   is (case Ice is
         when Ih  => (Lo => 251.165, Hi => T_Triple),
         when III => (Lo => 251.165, Hi => 256.164),
         when V   => (Lo => 256.164, Hi => 273.31),
         when VI  => (Lo => 273.31, Hi => 355.0),
         when VII => (Lo => 355.0, Hi => 715.0));

   function Bad_T (Reason : String) return Res.Result
   is (Res.Failed (Invalid_Input_Error ("t", Reason)));

   function Melting_Pressure (Ice : Ice_Form; T : Real) return Res.Result is
      Limits : constant Range_Values := Melting_Range (Ice);
      One    : constant Real := 1.0;
      Theta  : Real;
      P      : Real;
   begin
      if not (Ops.Is_Finite (T)
              and then T >= Limits.Lo
              and then T <= Limits.Hi)
      then
         return
           Bad_T
             ("must be finite and inside the melting range of the ice form");
      end if;
      case Ice is
         when Ih  =>
            Theta := T / Real (T_Triple);
            P := One;
            P := P + 1.19539337E6 * (One - Ops.Pow_F (Theta, 3.0));
            P := P + 8.08183159E4 * (One - Ops.Pow_F (Theta, 25.75));
            P := P + 3.33826860E3 * (One - Ops.Pow_F (Theta, 103.75));
            P := P * Real (P_Triple);

         when III =>
            Theta := T / 251.165;
            P :=
              (One - 0.299948 * (One - Ops.Pow_F (Theta, 60.0))) * 208.566E6;

         when V   =>
            Theta := T / 256.164;
            P := (One - 1.18721 * (One - Ops.Pow_F (Theta, 8.0))) * 350.1E6;

         when VI  =>
            Theta := T / 273.31;
            P := (One - 1.07476 * (One - Ops.Pow_F (Theta, 4.6))) * 632.4E6;

         when VII =>
            Theta := T / 355.0;
            P :=
              Ops.Exp
                (1.73683
                 * (One - One / Theta)
                 - 5.44606E-2 * (One - Ops.Pow_F (Theta, 5.0))
                 + 8.06106E-8 * (One - Ops.Pow_F (Theta, 22.0)))
              * 2216.0E6;
      end case;
      if Ops.Is_Finite (P) then
         return Res.Success (P);
      end if;
      return Res.Failed (No_Value_Error ("melting pressure is not finite"));
   end Melting_Pressure;

   function Sublimation_Pressure (T : Real) return Res.Result is
      Theta : Real;
      Sum   : Real;
      P     : Real;
   begin
      if not (Ops.Is_Finite (T)
              and then T >= 50.0
              and then T <= Real (T_Triple))
      then
         return Bad_T ("must be finite and in 50 K to 273.16 K");
      end if;
      Theta := T / Real (T_Triple);
      Sum := 0.0;
      Sum := Sum + (-21.2144006) * Ops.Pow_F (Theta, 3.33333333E-3);
      Sum := Sum + 27.3203819 * Ops.Pow_F (Theta, 1.20666667);
      Sum := Sum + (-6.10598130) * Ops.Pow_F (Theta, 1.70333333);
      P := Ops.Exp (Sum / Theta) * Real (P_Triple);
      if Ops.Is_Finite (P) and then P > 0.0 then
         return Res.Success (P);
      end if;
      return
        Res.Failed (No_Value_Error ("sublimation pressure is not finite"));
   end Sublimation_Pressure;

   function Melting_Slope (Ice : Ice_Form; T : Real) return Real;

   function Sublimation_Slope (T : Real) return Real;

   function Finish
     (Plain  : Res.Result;
      Slope  : Real;
      T      : Meas.Measured;
      Lo, Hi : Real) return Meas.Uncertain;

   --  d p / d t of the melting curve (exact chain rule).
   function Melting_Slope (Ice : Ice_Form; T : Real) return Real is
      One   : constant Real := 1.0;
      Theta : Real;
      P     : Real;
   begin
      case Ice is
         when Ih  =>
            Theta := T / Real (T_Triple);
            return
              Real (P_Triple) / Real (T_Triple)
              * (-3.0 * 1.19539337E6 * Ops.Pow_F (Theta, 2.0)
                 - 25.75 * 8.08183159E4 * Ops.Pow_F (Theta, 24.75)
                 - 103.75 * 3.33826860E3 * Ops.Pow_F (Theta, 102.75));

         when III =>
            Theta := T / 251.165;
            return
              208.566E6 * 0.299948 * 60.0 * Ops.Pow_F (Theta, 59.0) / 251.165;

         when V   =>
            Theta := T / 256.164;
            return
              350.1E6 * 1.18721 * 8.0 * Ops.Pow_F (Theta, 7.0) / 256.164;

         when VI  =>
            Theta := T / 273.31;
            return
              632.4E6 * 1.07476 * 4.6 * Ops.Pow_F (Theta, 3.6) / 273.31;

         when VII =>
            Theta := T / 355.0;
            P :=
              Ops.Exp
                (1.73683
                 * (One - One / Theta)
                 - 5.44606E-2 * (One - Ops.Pow_F (Theta, 5.0))
                 + 8.06106E-8 * (One - Ops.Pow_F (Theta, 22.0)))
              * 2216.0E6;
            return
              P / 355.0
              * (1.73683 / (Theta * Theta)
                 + 5.0 * 5.44606E-2 * Ops.Pow_F (Theta, 4.0)
                 - 22.0 * 8.06106E-8 * Ops.Pow_F (Theta, 21.0));
      end case;
   end Melting_Slope;

   --  d p / d t of the sublimation curve.
   function Sublimation_Slope (T : Real) return Real is
      Theta : constant Real := T / Real (T_Triple);
      Sum   : Real := 0.0;
      D     : Real;
      P     : Real;
   begin
      Sum := Sum + (-21.2144006) * Ops.Pow_F (Theta, 3.33333333E-3);
      Sum := Sum + 27.3203819 * Ops.Pow_F (Theta, 1.20666667);
      Sum := Sum + (-6.10598130) * Ops.Pow_F (Theta, 1.70333333);
      P := Ops.Exp (Sum / Theta) * Real (P_Triple);
      D :=
        (-21.2144006) * (3.33333333E-3 - 1.0)
        * Ops.Pow_F (Theta, 3.33333333E-3 - 2.0)
        + 27.3203819 * (1.20666667 - 1.0) * Ops.Pow_F (Theta, 1.20666667 - 2.0)
        + (-6.10598130) * (1.70333333 - 1.0)
          * Ops.Pow_F (Theta, 1.70333333 - 2.0);
      return P / Real (T_Triple) * D;
   end Sublimation_Slope;

   --  The shared tail: the slope, the std dev and the near-limit note.
   function Finish
     (Plain  : Res.Result;
      Slope  : Real;
      T      : Meas.Measured;
      Lo, Hi : Real) return Meas.Uncertain
   is
      U    : constant Real := T.Std_Dev;
      G    : Real := Slope;
      Sd   : Real;
      Info : Meas.Note;
   begin
      if Ops.Is_Finite (G) then
         Sd := Meas.Propagate_One (G, U);
      elsif U > 0.0 then
         Sd := Real'Last;
         G := Real'Last;
      else
         Sd := 0.0;
         G := 0.0;
      end if;
      if not Ops.Is_Finite (Sd) then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error
                ("unavailable: the slope with respect to t is infinite"));
      end if;
      if U > 0.0
        and then (T.Value - 2.0 * U < Lo or else T.Value + 2.0 * U > Hi)
      then
         Info := (Kind => Meas.Near_Limit, Input => Make ("t"));
      end if;
      return
        (Ok       => True,
         Value    => Plain.Value,
         Std_Dev  => Sd,
         Gradient => G,
         Info     => Info);
   end Finish;

   function Melting_Pressure
     (Ice : Ice_Form; T : Meas.Measured) return Meas.Uncertain
   is
      Limits : constant Range_Values := Melting_Range (Ice);
      Plain  : Res.Result;
   begin
      if not Meas.Valid_Std_Dev (T.Std_Dev) then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("std_dev", "must be finite and at least 0"));
      end if;
      Plain := Melting_Pressure (Ice, T.Value);
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return
        Finish
          (Plain, Melting_Slope (Ice, T.Value), T, Limits.Lo, Limits.Hi);
   end Melting_Pressure;

   function Sublimation_Pressure (T : Meas.Measured) return Meas.Uncertain is
      Plain : Res.Result;
   begin
      if not Meas.Valid_Std_Dev (T.Std_Dev) then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("std_dev", "must be finite and at least 0"));
      end if;
      Plain := Sublimation_Pressure (T.Value);
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return
        Finish
          (Plain, Sublimation_Slope (T.Value), T, 50.0, Real (T_Triple));
   end Sublimation_Pressure;

end Ricemath_Helmholtz.Water_Melting;
