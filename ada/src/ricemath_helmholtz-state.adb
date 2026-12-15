with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.State is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   use type M.Ideal_Power_Access;
   use type M.Ideal_Planck_Access;

   No_Power  : constant I.Power_Array (1 .. 0) := [];
   No_Planck : constant I.Planck_Array (1 .. 0) := [];

   function To_Array (V : State_Values) return State_Array
   is ([V.P,
        V.Z,
        V.U,
        V.H,
        V.S,
        V.A,
        V.G,
        V.Cv,
        V.Cp,
        V.W,
        V.Dp_Drho,
        V.Dp_Dt,
        V.Ln_Phi]);

   function State_At (Fluid : M.Fluid_Model; T, Rho : Real) return State_Result
   is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("t", T),
         F.Check_Positive ("rho", Rho)];
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      declare
         Dens : constant Real := Rho / Fluid.Rho_Red;
         Tau   : constant Real := Fluid.T_Red / T;
         Id    : constant I.Derivs_Result :=
           I.Alpha0
             (Fluid.A1,
              Fluid.A2,
              Fluid.C,
              (if Fluid.Ideal_Power = null
               then No_Power
               else Fluid.Ideal_Power.all),
              (if Fluid.Ideal_Planck = null
               then No_Planck
               else Fluid.Ideal_Planck.all),
              Dens,
              Tau);
         Re    : constant F.Derivs_Result :=
           R.Alphar (Fluid.Residual, Dens, Tau);
      begin
         if not Id.Ok then
            return (Ok => False, Failure => Id.Failure);
         elsif not Re.Ok then
            return (Ok => False, Failure => Re.Failure);
         end if;
         declare
            Ide : I.Derivs renames Id.Value;
            Rs  : F.Derivs renames Re.Value;
            RT  : constant Real := Fluid.R * T;
            X1  : constant Real := Dens * Rs.A_D;
            X2  : constant Real := Dens * Dens * Rs.A_DD;
            X3  : constant Real := Dens * Tau * Rs.A_DT;
            Dpr : constant Real := 1.0 + 2.0 * X1 + X2;
            Z   : constant Real := 1.0 + X1;
         begin
            if Dpr <= 0.0 or else Z <= 0.0 then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error
                      ("mechanically unstable state or nonpositive pressure"));
            end if;
            declare
               Tat : constant Real := Tau * (Ide.A_T + Rs.A_T);
               Ctt : constant Real := Tau * Tau * (Ide.A_TT + Rs.A_TT);
               Y   : constant Real := 1.0 + X1 - X3;
               W2  : constant Real :=
                 RT / Fluid.Molar_Mass * (Dpr - Y * Y / Ctt);
               Ar  : constant Real := Ide.A + Rs.A;
               Cv  : constant Real := -Fluid.R * Ctt;
            begin
               if W2 <= 0.0 then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error ("nonpositive squared speed of sound"));
               end if;
               declare
                  V : constant State_Values :=
                    (P       => Rho * RT * Z,
                     Z       => Z,
                     U       => RT * Tat,
                     H       => RT * (Z + Tat),
                     S       => Fluid.R * (Tat - Ar),
                     A       => RT * Ar,
                     G       => RT * (Ar + Z),
                     Cv      => Cv,
                     Cp      => Cv + Fluid.R * (Y * Y / Dpr),
                     W       => Ops.Sqrt (W2),
                     Dp_Drho => RT * Dpr,
                     Dp_Dt   => Rho * Fluid.R * Y,
                     Ln_Phi  => Rs.A + X1 - Ops.Ln_1P (X1));
               begin
                  for X of To_Array (V) loop
                     if not Ops.Is_Finite (X) then
                        return
                          (Ok      => False,
                           Failure =>
                             No_Value_Error
                               ("a state property is not a finite value"));
                     end if;
                  end loop;
                  return (Ok => True, Value => V);
               end;
            end;
         end;
      end;
   end State_At;

   function State_Derived
     (Fluid : M.Fluid_Model; T, Rho : Real) return Derived_Result
   is
      S : constant State_Result := State_At (Fluid, T, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         V  : State_Values renames S.Value;
         M2 : constant Real := Fluid.Molar_Mass;
         D  : constant Derived_Values :=
           (Kappa_T           => 1.0 / (Rho * V.Dp_Drho),
            Alpha_P           => V.Dp_Dt / (Rho * V.Dp_Drho),
            Mu_Jt             =>
              (T * (V.Dp_Dt / (Rho * V.Dp_Drho)) - 1.0) / (Rho * V.Cp),
            Kappa_S           => 1.0 / (Rho * M2 * V.W * V.W),
            Gamma             => V.Cp / V.Cv,
            Kappa_Isentropic  => Rho * M2 * V.W * V.W / V.P);
      begin
         if Ops.Is_Finite (D.Kappa_T)
           and then Ops.Is_Finite (D.Alpha_P)
           and then Ops.Is_Finite (D.Mu_Jt)
           and then Ops.Is_Finite (D.Kappa_S)
           and then Ops.Is_Finite (D.Gamma)
           and then Ops.Is_Finite (D.Kappa_Isentropic)
         then
            return (Ok => True, Value => D);
         end if;
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("a derived state property is not finite"));
      end;
   end State_Derived;

end Ricemath_Helmholtz.State;
