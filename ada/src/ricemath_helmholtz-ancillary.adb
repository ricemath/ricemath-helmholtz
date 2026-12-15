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
            return
              Res.Failed (Invalid_Input_Error ("n", "must be finite"));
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
          (P.Value
           * (T_Crit / T)
           * (-S1.Value / T_Crit - S.Value / T));
   end Ancillary_Pressure_Dt;

   function Ancillary_Liquid_Density_Dt
     (Terms : Term_Array; T_Crit, Rho_Crit, T : Real) return Res.Result
   is
      S1 : constant Res.Result :=
        Sum_Of_Powers (Terms, T_Crit, Rho_Crit, "rho_crit", T, True);
   begin
      return
        (if S1.Ok
         then Finite_Value (-Rho_Crit * S1.Value / T_Crit)
         else S1);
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
      return
        Finite_Value
          (-Rho_Crit * Ops.Exp (S.Value) * S1.Value / T_Crit);
   end Ancillary_Vapor_Density_Dt;

end Ricemath_Helmholtz.Ancillary;
