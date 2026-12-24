with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Density is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Eps : constant Real := Real'Model_Epsilon;

   --  Residual pressure, pressure slope, and reduced Gibbs energy up to a
   --  function of T. Ok is False when a value is not finite.
   type Press_Out (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Fv, S, K : Real;

         when False =>
            null;
      end case;
   end record;

   function Press
     (Fluid : M.Fluid_Model; P, RT, Tau, Rho : Real) return Press_Out;

   function Press
     (Fluid : M.Fluid_Model; P, RT, Tau, Rho : Real) return Press_Out
   is
      Dens : constant Real := Rho / Fluid.Rho_Red;
      Ar   : constant F.Derivs_Result := R.Alphar (Fluid.Residual, Dens, Tau);
   begin
      if not Ar.Ok then
         return (Ok => False);
      end if;
      declare
         X1 : constant Real := Dens * Ar.Value.A_D;
         Fv : constant Real := Rho * RT * (1.0 + X1) - P;
         S  : constant Real :=
           RT * (1.0 + 2.0 * X1 + Dens * Dens * Ar.Value.A_DD);
         K  : constant Real := X1 + Ar.Value.A + Ops.Ln (Dens);
      begin
         if Ops.Is_Finite (Fv)
           and then Ops.Is_Finite (S)
           and then Ops.Is_Finite (K)
         then
            return (Ok => True, Fv => Fv, S => S, K => K);
         end if;
         return (Ok => False);
      end;
   end Press;

   type Root (Found : Boolean := False) is record
      case Found is
         when True =>
            Rho : Real;

         when False =>
            null;
      end case;
   end record;

   --  Newton from Rho0; no root when a step leaves (0, rho_max] or the slope
   --  is not positive.
   function Branch
     (Fluid : M.Fluid_Model; P, RT, Tau, Rho0 : Real) return Root;

   function Branch (Fluid : M.Fluid_Model; P, RT, Tau, Rho0 : Real) return Root
   is
      Rho  : Real := Rho0;
      Prev : Real := Real'Last;
   begin
      for Step_No in 1 .. 200 loop
         declare
            Q : constant Press_Out := Press (Fluid, P, RT, Tau, Rho);
         begin
            if not Q.Ok or else Q.S <= 0.0 then
               return (Found => False);
            end if;
            declare
               Step    : constant Real := Q.Fv / Q.S;
               New_Rho : constant Real := Rho - Step;
               Size    : constant Real := abs Step;
            begin
               if not Ops.Is_Finite (New_Rho)
                 or else New_Rho <= 0.0
                 or else New_Rho > Fluid.Rho_Max
               then
                  return (Found => False);
               end if;
               if Size <= 4.0 * Eps * New_Rho
                 or else (Size <= 1024.0 * Eps * New_Rho and then Size >= Prev)
               then
                  return (Found => True, Rho => New_Rho);
               end if;
               Prev := Size;
               Rho := New_Rho;
            end;
         end;
      end loop;
      return (Found => False);
   end Branch;

   --  The Stable choice of two roots: the vapor root on a tie.
   function Stable
     (Fluid : M.Fluid_Model; P, RT, Tau, L, V : Real) return Res.Result;

   function Stable
     (Fluid : M.Fluid_Model; P, RT, Tau, L, V : Real) return Res.Result
   is
      Kl : constant Press_Out := Press (Fluid, P, RT, Tau, L);
      Kv : constant Press_Out := Press (Fluid, P, RT, Tau, V);
   begin
      if abs (L - V) <= 1024.0 * Eps * L then
         return Res.Success (V);
      elsif not Kl.Ok or else not Kv.Ok then
         return Res.Failed (No_Value_Error ("non-finite Gibbs energy"));
      end if;
      return Res.Success (if Kl.K < Kv.K then L else V);
   end Stable;

   function Density_Pt
     (Fluid : M.Fluid_Model; P, T : Real; Phase : Root_Phase) return Res.Result
   is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("p", P),
         F.Check_Positive ("t", T)];
   begin
      for C of Checks loop
         if not C.Ok then
            return Res.Failed (C.Failure);
         end if;
      end loop;
      declare
         RT  : constant Real := Fluid.R * T;
         Tau : constant Real := Fluid.T_Red / T;
         Vap : constant Root := Branch (Fluid, P, RT, Tau, P / RT);
         Top : constant Press_Out := Press (Fluid, P, RT, Tau, Fluid.Rho_Max);
         Liq : constant Root :=
           (if Top.Ok and then Top.Fv >= 0.0
            then Branch (Fluid, P, RT, Tau, Fluid.Rho_Max)
            else (Found => False));
      begin
         if Liq.Found and then Vap.Found then
            return
              (case Phase is
                 when Root_Liquid => Res.Success (Liq.Rho),
                 when Root_Vapor  => Res.Success (Vap.Rho),
                 when Root_Stable =>
                   Stable (Fluid, P, RT, Tau, Liq.Rho, Vap.Rho));
         elsif Liq.Found then
            return Res.Success (Liq.Rho);
         elsif Vap.Found then
            return Res.Success (Vap.Rho);
         end if;
         return
           Res.Failed
             (No_Value_Error ("neither density branch converged to a root"));
      end;
   end Density_Pt;

end Ricemath_Helmholtz.Density;
