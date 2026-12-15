with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Saturation is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Eps : constant Real := Real'Epsilon;

   type Eq_Out (Ok : Boolean := False) is record
      case Ok is
         when True =>
            J, K, Jd, Kd : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Equilibrium
     (Fluid : M.Fluid_Model; Dens, Tau : Real) return Eq_Out;

   function Equilibrium
     (Fluid : M.Fluid_Model; Dens, Tau : Real) return Eq_Out
   is
      Re : constant F.Derivs_Result := R.Alphar (Fluid.Residual, Dens, Tau);
   begin
      if not Re.Ok then
         return (Ok => False, Failure => Re.Failure);
      end if;
      declare
         X1 : constant Real := Dens * Re.Value.A_D;
      begin
         return
           (Ok => True,
            J  => Dens * (1.0 + X1),
            K  => X1 + Re.Value.A + Ops.Ln (Dens),
            Jd => 1.0 + 2.0 * X1 + Dens * Dens * Re.Value.A_DD,
            Kd =>
              2.0 * Re.Value.A_D + Dens * Re.Value.A_DD + 1.0 / Dens);
      end;
   end Equilibrium;

   function Fail_Conv (Reason : String) return Saturation_Result
   is (Ok => False, Failure => No_Convergence_Error (Reason));

   --  The result of a converged iteration: the trivial-solution check, then
   --  p = rho_v R t (1 + dv alphar_d).
   function Finish
     (Fluid : M.Fluid_Model; T, Tau, Dl, Dv : Real; Steps : Positive)
      return Saturation_Result;

   function Finish
     (Fluid : M.Fluid_Model; T, Tau, Dl, Dv : Real; Steps : Positive)
      return Saturation_Result
   is
      Rho_L : constant Real := Dl * Fluid.Rho_Red;
      Rho_V : constant Real := Dv * Fluid.Rho_Red;
      Re    : constant F.Derivs_Result := R.Alphar (Fluid.Residual, Dv, Tau);
   begin
      if Dl - Dv <= 9.5367431640625E-7 * Dl then
         return
           Fail_Conv ("saturation iteration reached the trivial solution");
      elsif not Re.Ok then
         return (Ok => False, Failure => Re.Failure);
      end if;
      declare
         P : constant Real :=
           Rho_V * Fluid.R * T * (1.0 + Dv * Re.Value.A_D);
      begin
         if Ops.Is_Finite (P)
           and then Ops.Is_Finite (Rho_L)
           and then Ops.Is_Finite (Rho_V)
         then
            return
              (Ok    => True,
               Value => (P, Rho_L, Rho_V, Steps));
         end if;
         return
           (Ok      => False,
            Failure => No_Value_Error ("saturation output is not finite"));
      end;
   end Finish;

   function Saturation_T
     (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real)
      return Saturation_Result
   is
      Checks : constant array (1 .. 6) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("t", T),
         F.Check_Rule ("t", T < Fluid.T_Crit, "must be less than t_crit"),
         F.Check_Positive ("rho_l0", Rho_L0),
         F.Check_Positive ("rho_v0", Vapor_Start),
         F.Check_Rule
           ("rho_v0", Vapor_Start < Rho_L0, "must be less than rho_l0")];
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      declare
         Tau  : constant Real := Fluid.T_Red / T;
         Dl   : Real := Rho_L0 / Fluid.Rho_Red;
         Dv   : Real := Vapor_Start / Fluid.Rho_Red;
         Prev : Real := Real'Last;
      begin
         for Steps in 1 .. 100 loop
            declare
               L : constant Eq_Out := Equilibrium (Fluid, Dl, Tau);
               V : constant Eq_Out := Equilibrium (Fluid, Dv, Tau);
            begin
               if not L.Ok then
                  return (Ok => False, Failure => L.Failure);
               elsif not V.Ok then
                  return (Ok => False, Failure => V.Failure);
               end if;
               declare
                  Det : constant Real := V.Jd * L.Kd - L.Jd * V.Kd;
                  Dk  : constant Real := V.K - L.K;
                  Dj  : constant Real := V.J - L.J;
                  Sl  : constant Real := (Dk * V.Jd - Dj * V.Kd) / Det;
                  Sv  : constant Real := (Dk * L.Jd - Dj * L.Kd) / Det;
                  E   : Real;
               begin
                  Dl := Dl + Sl;
                  Dv := Dv + Sv;
                  if not (Ops.Is_Finite (Dl)
                          and then Ops.Is_Finite (Dv)
                          and then Dl > Dv
                          and then Dv > 0.0)
                  then
                     return
                       Fail_Conv
                         ("Newton densities must be finite and satisfy"
                          & " delta_l > delta_v > 0");
                  end if;
                  E := Real'Max (abs Sl / Dl, abs Sv / Dv);
                  if E <= 4.0 * Eps
                    or else (E <= 1024.0 * Eps and then E >= Prev)
                  then
                     return Finish (Fluid, T, Tau, Dl, Dv, Steps);
                  end if;
                  Prev := E;
               end;
            end;
         end loop;
         return Fail_Conv ("saturation iteration exceeded 100 steps");
      end;
   end Saturation_T;

   function Vaporization
     (Fluid : M.Fluid_Model; T, Rho_L0, Vapor_Start : Real)
      return Vaporization_Result
   is
      Sat : constant Saturation_Result :=
        Saturation_T (Fluid, T, Rho_L0, Vapor_Start);
   begin
      if not Sat.Ok then
         return (Ok => False, Failure => Sat.Failure);
      end if;
      declare
         L : constant S.State_Result := S.State_At (Fluid, T, Sat.Value.Rho_L);
         V : constant S.State_Result := S.State_At (Fluid, T, Sat.Value.Rho_V);
      begin
         if not L.Ok then
            return (Ok => False, Failure => L.Failure);
         elsif not V.Ok then
            return (Ok => False, Failure => V.Failure);
         end if;
         declare
            Dh : constant Real := V.Value.H - L.Value.H;
            Ds : constant Real := V.Value.S - L.Value.S;
            Dp : constant Real :=
              Dh / (T * (1.0 / Sat.Value.Rho_V - 1.0 / Sat.Value.Rho_L));
         begin
            if Ops.Is_Finite (Dh)
              and then Ops.Is_Finite (Ds)
              and then Ops.Is_Finite (Dp)
            then
               return (Ok => True, Value => (Sat.Value, Dh, Ds, Dp));
            end if;
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error ("vaporization output is not finite"));
         end;
      end;
   end Vaporization;

   --  Slope of density, enthalpy and entropy along one saturated branch.
   type Branch_Out (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Drho, Dh, C_Sat : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Branch_Slopes
     (Fluid : M.Fluid_Model; T, Rho, D : Real) return Branch_Out;

   function Branch_Slopes
     (Fluid : M.Fluid_Model; T, Rho, D : Real) return Branch_Out
   is
      St : constant S.State_Result := S.State_At (Fluid, T, Rho);
   begin
      if not St.Ok then
         return (Ok => False, Failure => St.Failure);
      end if;
      declare
         V    : S.State_Values renames St.Value;
         Drho : constant Real := (D - V.Dp_Dt) / V.Dp_Drho;
      begin
         return
           (Ok    => True,
            Drho  => Drho,
            Dh    =>
              V.Cv + V.Dp_Dt / Rho
              + (V.Dp_Drho / Rho - T * V.Dp_Dt / (Rho * Rho)) * Drho,
            C_Sat => V.Cv - T * V.Dp_Dt / (Rho * Rho) * Drho);
      end;
   end Branch_Slopes;

   function Saturation_Slopes
     (Fluid : M.Fluid_Model; T, Liquid0, Vapor0 : Real) return Slopes_Result
   is
      Vap : constant Vaporization_Result :=
        Vaporization (Fluid, T, Liquid0, Vapor0);
   begin
      if not Vap.Ok then
         return (Ok => False, Failure => Vap.Failure);
      end if;
      declare
         L : constant Branch_Out :=
           Branch_Slopes (Fluid, T, Vap.Value.Sat.Rho_L, Vap.Value.Dp_Dt);
         V : constant Branch_Out :=
           Branch_Slopes (Fluid, T, Vap.Value.Sat.Rho_V, Vap.Value.Dp_Dt);
      begin
         if not L.Ok then
            return (Ok => False, Failure => L.Failure);
         elsif not V.Ok then
            return (Ok => False, Failure => V.Failure);
         end if;
         declare
            All_Slopes : constant array (1 .. 6) of Real :=
              [L.Drho, L.Dh, L.C_Sat, V.Drho, V.Dh, V.C_Sat];
         begin
            for X of All_Slopes loop
               if not Ops.Is_Finite (X) then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error ("saturation slope is not finite"));
               end if;
            end loop;
         end;
         return
           (Ok    => True,
            Value =>
              (Vap.Value,
               L.Drho,
               V.Drho,
               L.Dh,
               V.Dh,
               L.C_Sat,
               V.C_Sat));
      end;
   end Saturation_Slopes;

end Ricemath_Helmholtz.Saturation;
