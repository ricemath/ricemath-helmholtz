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

end Ricemath_Helmholtz.Water_Melting;
