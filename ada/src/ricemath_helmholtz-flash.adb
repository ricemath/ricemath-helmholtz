with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Flash is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Tol_Factor : constant Real := 1024.0;

   function Failed_Pt (E : Error) return Pt_Result
   is (Ok => False, Failure => E);

   function Flash_Pt (Fluid : M.Fluid_Model; P, T : Real) return Pt_Result is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("p", P),
         F.Check_Positive ("t", T)];
   begin
      for C of Checks loop
         if not C.Ok then
            return Failed_Pt (C.Failure);
         end if;
      end loop;
      declare
         Rho : constant D.Res.Result :=
           D.Density_Pt (Fluid, P, T, D.Root_Stable);
      begin
         if not Rho.Ok then
            return Failed_Pt (Rho.Failure);
         end if;
         declare
            Props : constant ST.State_Result :=
              ST.State_At (Fluid, T, Rho.Value);
         begin
            if not Props.Ok then
               return Failed_Pt (Props.Failure);
            end if;
            return
              (Ok    => True,
               Value =>
                 (Phase =>
                    (if T > Fluid.T_Crit and then P > Fluid.P_Crit
                     then Flash_Supercritical
                     elsif Rho.Value > Fluid.Rho_Crit
                     then Flash_Liquid
                     else Flash_Vapor),
                  Rho   => Rho.Value,
                  State => Props.Value));
         end;
      end;
   end Flash_Pt;

   --  The enthalpy or the entropy of the state at (t, rho).
   function Property
     (Fluid : M.Fluid_Model; T, Rho : Real; Entropy : Boolean)
      return D.Res.Result;

   function Property
     (Fluid : M.Fluid_Model; T, Rho : Real; Entropy : Boolean)
      return D.Res.Result
   is
      Sv : constant ST.State_Result := ST.State_At (Fluid, T, Rho);
   begin
      if not Sv.Ok then
         return D.Res.Failed (Sv.Failure);
      end if;
      return D.Res.Success (if Entropy then Sv.Value.S else Sv.Value.H);
   end Property;

   type Coexistence (Found : Boolean := False) is record
      case Found is
         when True =>
            Sat : SP.Saturation (Ok => True);

         when False =>
            null;
      end case;
   end record;

   --  The saturation point at pressure P with t in [lo, hi], if any.
   function Find_Coexistence
     (Fluid : M.Fluid_Model; P, Lo, Hi : Real) return Coexistence;

   function Find_Coexistence
     (Fluid : M.Fluid_Model; P, Lo, Hi : Real) return Coexistence
   is
      Top : constant Real := (if Hi < Fluid.T_Crit then Hi else Fluid.T_Crit);
   begin
      if P >= Fluid.P_Crit or else Lo >= Fluid.T_Crit then
         return (Found => False);
      end if;
      for K in 0 .. 63 loop
         declare
            T : constant Real :=
              Lo + (Top - Lo) * Real (Long_Float (K) / 64.0);
            L : constant D.Res.Result :=
              D.Density_Pt (Fluid, P, T, D.Root_Liquid);
            V : constant D.Res.Result :=
              D.Density_Pt (Fluid, P, T, D.Root_Vapor);
         begin
            if L.Ok
              and then V.Ok
              and then not (L.Value - V.Value
                            <= Tol_Factor * Real'Epsilon * L.Value)
            then
               declare
                  Sat : constant SP.Saturation :=
                    SP.Saturation_P (Fluid, P, T, L.Value, V.Value);
               begin
                  if Sat.Ok
                    and then Sat.T >= Lo
                    and then Sat.T <= Hi
                    and then Sat.Rho_L <= Fluid.Rho_Max
                    and then Sat.Rho_L - Sat.Rho_V
                             > Tol_Factor * Real'Epsilon * Sat.Rho_L
                  then
                     return (Found => True, Sat => Sat);
                  end if;
               end;
            end if;
         end;
      end loop;
      return (Found => False);
   end Find_Coexistence;

   type Mixture (Ok : Boolean := False; Found : Boolean := False) is record
      case Ok is
         when True =>
            case Found is
               when True =>
                  Value : Px_Values;

               when False =>
                  null;
            end case;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The mixture on the saturation line with the target property.
   function Mix
     (Fluid   : M.Fluid_Model;
      Sat     : SP.Saturation;
      Target  : Real;
      Entropy : Boolean) return Mixture;

   function Mix
     (Fluid   : M.Fluid_Model;
      Sat     : SP.Saturation;
      Target  : Real;
      Entropy : Boolean) return Mixture
   is
      L : constant D.Res.Result :=
        Property (Fluid, Sat.T, Sat.Rho_L, Entropy);
      V : constant D.Res.Result :=
        Property (Fluid, Sat.T, Sat.Rho_V, Entropy);
   begin
      if not L.Ok then
         return (Ok => False, Found => False, Failure => L.Failure);
      elsif not V.Ok then
         return (Ok => False, Found => False, Failure => V.Failure);
      end if;
      declare
         Span : constant Real := V.Value - L.Value;
         Tol  : constant Real :=
           Tol_Factor * Real'Epsilon * (abs L.Value + abs V.Value);
         Q    : Real;
      begin
         if Span <= 0.0
           or else Target < L.Value - Tol
           or else Target > V.Value + Tol
         then
            return (Ok => True, Found => False);
         end if;
         Q :=
           (if Target <= L.Value
            then 0.0
            elsif Target >= V.Value
            then 1.0
            else (Target - L.Value) / Span);
         return
           (Ok    => True,
            Found => True,
            Value =>
              (T           => Sat.T,
               Rho         => 1.0 / ((1.0 - Q) / Sat.Rho_L + Q / Sat.Rho_V),
               Has_Quality => True,
               Quality     => Q));
      end;
   end Mix;

   function Failed_Px (E : Error) return Px_Result
   is (Ok => False, Failure => E);

   --  The checks of flash_ph and flash_ps, in order.
   function Check_Px
     (Fluid : M.Fluid_Model; P, Target, Lo, Hi : Real; Entropy : Boolean)
      return F.Check_Result;

   function Check_Px
     (Fluid : M.Fluid_Model; P, Target, Lo, Hi : Real; Entropy : Boolean)
      return F.Check_Result
   is
      Checks : constant array (1 .. 6) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("p", P),
         F.Check_Finite ((if Entropy then "s" else "h"), Target),
         F.Check_Positive ("t_lo", Lo),
         F.Check_Finite ("t_hi", Hi),
         F.Check_Rule ("t_hi", Hi > Lo, "must be above t_lo")];
   begin
      for C of Checks loop
         if not C.Ok then
            return C;
         end if;
      end loop;
      return (Ok => True);
   end Check_Px;

   type Evaluation (Ok : Boolean := False) is record
      case Ok is
         when True =>
            G, Rho : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The property minus the target at (t, stable density at p).
   function Evaluate
     (Fluid   : M.Fluid_Model;
      P, T    : Real;
      Target  : Real;
      Entropy : Boolean) return Evaluation;

   function Evaluate
     (Fluid   : M.Fluid_Model;
      P, T    : Real;
      Target  : Real;
      Entropy : Boolean) return Evaluation
   is
      Rho : constant D.Res.Result :=
        D.Density_Pt (Fluid, P, T, D.Root_Stable);
   begin
      if not Rho.Ok then
         return (Ok => False, Failure => Rho.Failure);
      end if;
      declare
         Pr : constant D.Res.Result := Property (Fluid, T, Rho.Value, Entropy);
      begin
         if not Pr.Ok then
            return (Ok => False, Failure => Pr.Failure);
         end if;
         return (Ok => True, G => Pr.Value - Target, Rho => Rho.Value);
      end;
   end Evaluate;

   function Single_Phase (T, Rho : Real) return Px_Result
   is (Ok    => True,
       Value =>
         (T => T, Rho => Rho, Has_Quality => False, Quality => 0.0));

   --  The bisection on the temperature of flash_px.
   function Bisect_Px
     (Fluid        : M.Fluid_Model;
      P, Target    : Real;
      Lo_In, Hi_In : Real;
      Entropy      : Boolean) return Px_Result;

   function Bisect_Px
     (Fluid        : M.Fluid_Model;
      P, Target    : Real;
      Lo_In, Hi_In : Real;
      Entropy      : Boolean) return Px_Result
   is
      Lo : Real := Lo_In;
      Hi : Real := Hi_In;
      Ea : constant Evaluation := Evaluate (Fluid, P, Lo, Target, Entropy);
      Eb : constant Evaluation := Evaluate (Fluid, P, Hi, Target, Entropy);
      A  : Real;
   begin
      if not Ea.Ok then
         return Failed_Px (Ea.Failure);
      elsif not Eb.Ok then
         return Failed_Px (Eb.Failure);
      end if;
      A := Ea.G;
      if A = 0.0 then
         return Single_Phase (Lo, Ea.Rho);
      elsif Eb.G = 0.0 then
         return Single_Phase (Hi, Eb.Rho);
      elsif (A > 0.0) = (Eb.G > 0.0) then
         return Failed_Px (No_Value_Error ("no temperature sign change"));
      end if;
      for Step in 1 .. 200 loop
         declare
            T : constant Real := Lo + 0.5 * (Hi - Lo);
            E : constant Evaluation :=
              Evaluate (Fluid, P, T, Target, Entropy);
         begin
            if not E.Ok then
               return Failed_Px (E.Failure);
            elsif E.G = 0.0 or else T <= Lo or else T >= Hi then
               return Single_Phase (T, E.Rho);
            elsif (E.G > 0.0) = (A > 0.0) then
               Lo := T;
               A := E.G;
            else
               Hi := T;
            end if;
         end;
      end loop;
      return
        Failed_Px
          (No_Convergence_Error ("flash temperature iteration exhausted"));
   end Bisect_Px;

   function Flash_Px
     (Fluid     : M.Fluid_Model;
      P, Target : Real;
      Lo, Hi    : Real;
      Entropy   : Boolean) return Px_Result;

   function Flash_Px
     (Fluid     : M.Fluid_Model;
      P, Target : Real;
      Lo, Hi    : Real;
      Entropy   : Boolean) return Px_Result
   is
      C : constant F.Check_Result :=
        Check_Px (Fluid, P, Target, Lo, Hi, Entropy);
   begin
      if not C.Ok then
         return Failed_Px (C.Failure);
      end if;
      declare
         Co : constant Coexistence := Find_Coexistence (Fluid, P, Lo, Hi);
      begin
         if Co.Found then
            declare
               Mx : constant Mixture := Mix (Fluid, Co.Sat, Target, Entropy);
            begin
               if not Mx.Ok then
                  return Failed_Px (Mx.Failure);
               elsif Mx.Found then
                  return (Ok => True, Value => Mx.Value);
               end if;
            end;
         end if;
      end;
      return Bisect_Px (Fluid, P, Target, Lo, Hi, Entropy);
   end Flash_Px;

   function Flash_Ph
     (Fluid : M.Fluid_Model; P, H, T_Lo, T_Hi : Real) return Px_Result
   is (Flash_Px (Fluid, P, H, T_Lo, T_Hi, False));

   function Flash_Ps
     (Fluid : M.Fluid_Model; P, S, T_Lo, T_Hi : Real) return Px_Result
   is (Flash_Px (Fluid, P, S, T_Lo, T_Hi, True));

   function Check_Quality (Q : Real) return F.Check_Result
   is (F.Check_Rule
         ("quality",
          Ops.Is_Finite (Q) and then Q >= 0.0 and then Q <= 1.0,
          "must be finite and between 0 and 1 inclusive"));

   function Quality_State
     (Fluid         : M.Fluid_Model;
      T, P, Quality : Real;
      Rho_L, Rho_V  : Real) return Quality_Result;

   function Quality_State
     (Fluid         : M.Fluid_Model;
      T, P, Quality : Real;
      Rho_L, Rho_V  : Real) return Quality_Result
   is
      L : constant ST.State_Result := ST.State_At (Fluid, T, Rho_L);
      V : constant ST.State_Result := ST.State_At (Fluid, T, Rho_V);
   begin
      if not L.Ok then
         return (Ok => False, Failure => L.Failure);
      elsif not V.Ok then
         return (Ok => False, Failure => V.Failure);
      end if;
      return
        (Ok    => True,
         Value =>
           (T     => T,
            P     => P,
            Rho_L => Rho_L,
            Rho_V => Rho_V,
            Rho   => 1.0 / ((1.0 - Quality) / Rho_L + Quality / Rho_V),
            U     => L.Value.U + Quality * (V.Value.U - L.Value.U),
            H     => L.Value.H + Quality * (V.Value.H - L.Value.H),
            S     => L.Value.S + Quality * (V.Value.S - L.Value.S)));
   end Quality_State;

   function Flash_Tq
     (Fluid : M.Fluid_Model; T, Quality, Rho_L0, Vapor_Start : Real)
      return Quality_Result
   is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid), F.Check_Positive ("t", T), Check_Quality (Quality)];
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      declare
         Sat : constant SA.Saturation_Result :=
           SA.Saturation_T (Fluid, T, Rho_L0, Vapor_Start);
      begin
         if not Sat.Ok then
            return (Ok => False, Failure => Sat.Failure);
         end if;
         return
           Quality_State
             (Fluid,
              T,
              Sat.Value.P,
              Quality,
              Sat.Value.Rho_L,
              Sat.Value.Rho_V);
      end;
   end Flash_Tq;

   function Flash_Pq
     (Fluid                           : M.Fluid_Model;
      P, Quality, T0, Rho_L0, Vapor_Start : Real) return Quality_Result
   is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid), F.Check_Positive ("p", P), Check_Quality (Quality)];
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      declare
         Sat : constant SP.Saturation :=
           SP.Saturation_P (Fluid, P, T0, Rho_L0, Vapor_Start);
      begin
         if not Sat.Ok then
            return (Ok => False, Failure => Sat.Failure);
         end if;
         return Quality_State (Fluid, Sat.T, P, Quality, Sat.Rho_L, Sat.Rho_V);
      end;
   end Flash_Pq;

   function Single_State
     (Fluid : M.Fluid_Model; T, Rho : Real) return Density_Result;

   function Single_State
     (Fluid : M.Fluid_Model; T, Rho : Real) return Density_Result
   is
      Sv : constant ST.State_Result := ST.State_At (Fluid, T, Rho);
   begin
      if not Sv.Ok then
         return (Ok => False, Failure => Sv.Failure);
      end if;
      return
        (Ok    => True,
         Value => (Two_Phase => False, Single => Sv.Value));
   end Single_State;

   function Flash_Trho
     (Fluid : M.Fluid_Model; T, Rho, Rho_L0, Vapor_Start : Real)
      return Density_Result
   is
      Checks : constant array (1 .. 6) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("t", T),
         F.Check_Positive ("rho", Rho),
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
      if T >= Fluid.T_Crit then
         return Single_State (Fluid, T, Rho);
      end if;
      declare
         Sat : constant SA.Saturation_Result :=
           SA.Saturation_T (Fluid, T, Rho_L0, Vapor_Start);
      begin
         if not Sat.Ok then
            return (Ok => False, Failure => Sat.Failure);
         elsif Rho >= Sat.Value.Rho_L or else Rho <= Sat.Value.Rho_V then
            return Single_State (Fluid, T, Rho);
         end if;
         declare
            Q : constant Real :=
              (1.0 / Rho - 1.0 / Sat.Value.Rho_L)
              / (1.0 / Sat.Value.Rho_V - 1.0 / Sat.Value.Rho_L);
            Fl : constant Quality_Result :=
              Flash_Tq (Fluid, T, Q, Sat.Value.Rho_L, Sat.Value.Rho_V);
         begin
            if not Fl.Ok then
               return (Ok => False, Failure => Fl.Failure);
            end if;
            return
              (Ok    => True,
               Value =>
                 (Two_Phase => True, Quality => Q, Flash => Fl.Value));
         end;
      end;
   end Flash_Trho;

end Ricemath_Helmholtz.Flash;
