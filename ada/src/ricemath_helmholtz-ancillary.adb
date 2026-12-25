with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Ancillary is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   function Bad_Positive (Name : String) return Res.Result
   is (Res.Failed
         (Invalid_Input_Error (Name, "must be finite and greater than 0")));

   function Finite_Value (V : Real) return Res.Result
   is (if Ops.Is_Finite (V)
       then Res.Success (V)
       else
         Res.Failed
           (No_Value_Error
              ("the ancillary value is not a finite value of the type")));

   function Sum_Of_Powers
     (Terms      : Term_Array;
      T_Crit     : Real;
      X_Crit     : Real;
      X_Name     : String;
      T          : Real;
      Derivative : Boolean) return Res.Result
   is
      Theta : Real;
      S     : Real := 0.0;
   begin
      for Item of Terms loop
         if not Ops.Is_Finite (Item.N) then
            return Res.Failed (Invalid_Input_Error ("n", "must be finite"));
         elsif not (Ops.Is_Finite (Item.T) and then Item.T > 0.0) then
            return Bad_Positive ("t");
         end if;
      end loop;
      if not (Ops.Is_Finite (T_Crit) and then T_Crit > 0.0) then
         return Bad_Positive ("t_crit");
      elsif not (Ops.Is_Finite (X_Crit) and then X_Crit > 0.0) then
         return Bad_Positive (X_Name);
      elsif not (Ops.Is_Finite (T) and then T > 0.0 and then T <= T_Crit) then
         return
           Res.Failed
             (Invalid_Input_Error
                ("t", "must be finite, greater than 0 and at most t_crit"));
      end if;
      --  Not 1 - t / t_crit: near t_crit this keeps the digits.
      Theta := (T_Crit - T) / T_Crit;
      for Item of Terms loop
         if Derivative then
            S := S + Item.N * Item.T * Ops.Pow_F (Theta, Item.T - 1.0);
         else
            S := S + Item.N * Ops.Pow_F (Theta, Item.T);
         end if;
      end loop;
      return Res.Success (S);
   end Sum_Of_Powers;

   function Ancillary_Pressure
     (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result
   is
      S : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, P_Crit, "p_crit", T, False);
   begin
      if not S.Ok then
         return S;
      end if;
      return Finite_Value (P_Crit * Ops.Exp (T_Crit / T * S.Value));
   end Ancillary_Pressure;

   function Ancillary_Temperature
     (Terms : Term_Array; T_Crit, P_Crit, T_Min, P : Real) return Res.Result
   is
      Top   : constant Res.Result :=
        Ancillary_Pressure (Terms, T_Crit, P_Crit, T_Crit);
      Lower : Res.Result;
      Lo    : Real := T_Min;
      Hi    : Real := T_Crit;
   begin
      if not Top.Ok then
         return Top;
      elsif not (Ops.Is_Finite (T_Min) and then T_Min > 0.0) then
         return Bad_Positive ("t_min");
      elsif not (T_Min < T_Crit) then
         return
           Res.Failed (Invalid_Input_Error ("t_min", "must be below t_crit"));
      elsif not (Ops.Is_Finite (P) and then P > 0.0) then
         return Bad_Positive ("p");
      elsif not (P < P_Crit) then
         return
           Res.Failed (Invalid_Input_Error ("p", "must be below p_crit"));
      end if;
      Lower := Ancillary_Pressure (Terms, T_Crit, P_Crit, T_Min);
      if not Lower.Ok then
         return Lower;
      elsif P < Lower.Value then
         return
           Res.Failed (No_Value_Error ("pressure below ancillary bracket"));
      elsif P = Lower.Value then
         return Res.Success (T_Min);
      end if;
      for Step in 1 .. 200 loop
         declare
            T  : constant Real := Lo + (Hi - Lo) / 2.0;
            Q  : constant Res.Result :=
              Ancillary_Pressure (Terms, T_Crit, P_Crit, T);
            Rs : Real;
         begin
            if not Q.Ok then
               return Q;
            end if;
            Rs := Ops.Ln (Q.Value / P);
            if Rs = 0.0 or else Hi - Lo <= 4.0 * Real'Model_Epsilon * T then
               return Res.Success (T);
            elsif Rs < 0.0 then
               Lo := T;
            else
               Hi := T;
            end if;
         end;
      end loop;
      return
        Res.Failed
          (No_Convergence_Error ("ancillary temperature bisection exhausted"));
   end Ancillary_Temperature;

   function Ancillary_Liquid_Density
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result
   is
      S : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, False);
   begin
      if not S.Ok then
         return S;
      end if;
      return Finite_Value (Rho_Crit * (1.0 + S.Value));
   end Ancillary_Liquid_Density;

   function Ancillary_Vapor_Density
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result
   is
      S : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, False);
   begin
      if not S.Ok then
         return S;
      end if;
      return Finite_Value (Rho_Crit * Ops.Exp (S.Value));
   end Ancillary_Vapor_Density;

   function Surface_Tension
     (Terms : Term_Array; T_Crit, T : Real) return Res.Result
   is
      S : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, 1.0, "t_crit", T, False);
   begin
      return (if S.Ok then Finite_Value (S.Value) else S);
   end Surface_Tension;

   function Surface_Tension_Dt
     (Terms : Term_Array; T_Crit, T : Real) return Res.Result
   is
      S1 : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, 1.0, "t_crit", T, True);
   begin
      return (if S1.Ok then Finite_Value (-S1.Value / T_Crit) else S1);
   end Surface_Tension_Dt;

   --  The Rust function checks, then calls the pressure, then the slope sum.
   function Ancillary_Pressure_Dt
     (Terms : Term_Array; T_Crit, P_Crit, T : Real) return Res.Result
   is
      S  : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, P_Crit, "p_crit", T, False);
      P  : constant Res.Result :=
        (if S.Ok then Ancillary_Pressure (Terms, T_Crit, P_Crit, T) else S);
      S1 : constant Res.Result :=
        (if P.Ok
         then Sum_Of_Powers (Terms, T_Crit, P_Crit, "p_crit", T, True)
         else P);
   begin
      if not S1.Ok then
         return S1;
      end if;
      return
        Finite_Value
          (P.Value * (T_Crit / T) * (-S1.Value / T_Crit - S.Value / T));
   end Ancillary_Pressure_Dt;

   function Ancillary_Liquid_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result
   is
      S1 : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, True);
   begin
      return
        (if S1.Ok then Finite_Value (-Rho_Crit * S1.Value / T_Crit) else S1);
   end Ancillary_Liquid_Density_Dt;

   function Ancillary_Vapor_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result
   is
      S  : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, False);
      S1 : constant Res.Result :=
        (if S.Ok
         then Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, True)
         else S);
   begin
      if not S1.Ok then
         return S1;
      end if;
      return Finite_Value (-Rho_Crit * Ops.Exp (S.Value) * S1.Value / T_Crit);
   end Ancillary_Vapor_Density_Dt;

   --  Which function a shared routine works for.
   type Kind is
     (Pressure,
      Pressure_Dt,
      Liquid,
      Liquid_Dt,
      Vapor,
      Vapor_Dt,
      Tension,
      Tension_Dt);

   function Plain
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit, T : Real)
      return Res.Result;

   function Plain
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit, T : Real) return Res.Result
   is
   begin
      case K is
         when Pressure    =>
            return Ancillary_Pressure (Terms, T_Crit, X_Crit, T);

         when Pressure_Dt =>
            return Ancillary_Pressure_Dt (Terms, T_Crit, X_Crit, T);

         when Liquid      =>
            return Ancillary_Liquid_Density (Terms, T_Crit, X_Crit, T);

         when Liquid_Dt   =>
            return Ancillary_Liquid_Density_Dt (Terms, T_Crit, X_Crit, T);

         when Vapor       =>
            return Ancillary_Vapor_Density (Terms, T_Crit, X_Crit, T);

         when Vapor_Dt    =>
            return Ancillary_Vapor_Density_Dt (Terms, T_Crit, X_Crit, T);

         when Tension     =>
            return Surface_Tension (Terms, T_Crit, T);

         when Tension_Dt  =>
            return Surface_Tension_Dt (Terms, T_Crit, T);
      end case;
   end Plain;

   --  The derivative of the function K with respect to t, exact (sums of
   --  powers of theta). The inputs are already checked.
   function Slope
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit, T : Real) return Real;

   function Slope
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit, T : Real) return Real
   is
      Theta     : constant Real := (T_Crit - T) / T_Crit;
      S, S1, S2 : Real := 0.0;
   begin
      for Item of Terms loop
         if abs Item.N > 0.0 then
            S := S + Item.N * Ops.Pow_F (Theta, Item.T);
            S1 := S1 + Item.N * Item.T * Ops.Pow_F (Theta, Item.T - 1.0);
            if abs (Item.T - 1.0) > 0.0 then
               S2 :=
                 S2
                 + Item.N
                   * Item.T
                   * (Item.T - 1.0)
                   * Ops.Pow_F (Theta, Item.T - 2.0);
            end if;
         end if;
      end loop;
      declare
         A1 : constant Real := -S1 / T - T_Crit * S / (T * T);
         A2 : constant Real :=
           S2
           / (T_Crit * T)
           + 2.0 * S1 / (T * T)
           + 2.0 * T_Crit * S / (T * T * T);
      begin
         case K is
            when Pressure    =>
               return X_Crit * Ops.Exp (T_Crit * S / T) * A1;

            when Pressure_Dt =>
               return X_Crit * Ops.Exp (T_Crit * S / T) * (A1 * A1 + A2);

            when Liquid      =>
               return -X_Crit * S1 / T_Crit;

            when Liquid_Dt   =>
               return X_Crit * S2 / (T_Crit * T_Crit);

            when Vapor       =>
               return -X_Crit * Ops.Exp (S) * S1 / T_Crit;

            when Vapor_Dt    =>
               return
                 X_Crit * Ops.Exp (S) * (S1 * S1 + S2) / (T_Crit * T_Crit);

            when Tension     =>
               return -S1 / T_Crit;

            when Tension_Dt  =>
               return S2 / (T_Crit * T_Crit);
         end case;
      end;
   end Slope;

   function Run
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain;

   function Run
     (K : Kind; Terms : Term_Array; T_Crit, X_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is
      U    : constant Real := T.Std_Dev;
      P    : Res.Result;
      G    : Real;
      Sd   : Real;
      Info : Meas.Note;
   begin
      if not Meas.Valid_Std_Dev (U) then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("std_dev", "must be finite and at least 0"));
      end if;
      P := Plain (K, Terms, T_Crit, X_Crit, T.Value);
      if not P.Ok then
         return (Ok => False, Failure => P.Failure);
      end if;
      G := Slope (K, Terms, T_Crit, X_Crit, T.Value);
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
        and then (T.Value - 2.0 * U <= 0.0 or else T.Value + 2.0 * U > T_Crit)
      then
         Info := (Kind => Meas.Near_Limit, Input => Make ("t"));
      end if;
      return
        (Ok       => True,
         Value    => P.Value,
         Std_Dev  => Sd,
         Gradient => G,
         Info     => Info);
   end Run;

   function Ancillary_Pressure
     (Terms : Term_Array; T_Crit, P_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Pressure, Terms, T_Crit, P_Crit, T));

   function Ancillary_Pressure_Dt
     (Terms : Term_Array; T_Crit, P_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Pressure_Dt, Terms, T_Crit, P_Crit, T));

   function Ancillary_Liquid_Density
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Liquid, Terms, T_Crit, Rho_Crit, T));

   function Ancillary_Liquid_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Liquid_Dt, Terms, T_Crit, Rho_Crit, T));

   function Ancillary_Vapor_Density
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Vapor, Terms, T_Crit, Rho_Crit, T));

   function Ancillary_Vapor_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Vapor_Dt, Terms, T_Crit, Rho_Crit, T));

   function Surface_Tension
     (Terms : Term_Array; T_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Tension, Terms, T_Crit, 1.0, T));

   function Surface_Tension_Dt
     (Terms : Term_Array; T_Crit : Real; T : Meas.Measured)
      return Meas.Uncertain
   is (Run (Tension_Dt, Terms, T_Crit, 1.0, T));

end Ricemath_Helmholtz.Ancillary;
