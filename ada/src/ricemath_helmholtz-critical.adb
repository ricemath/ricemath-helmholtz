with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Critical is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);
   package Sc is new Ricemath_Helmholtz.Results (Real);

   Eps : constant Real := Real'Model_Epsilon;

   No_Critical : constant Error :=
     No_Convergence_Error ("critical point iteration failed");

   No_Bracket : constant Error := No_Value_Error ("no spinodal bracket");

   No_Interval : constant Error :=
     No_Value_Error ("no pressure interval between the spinodals");

   function Bad (E : Error) return Critical_Result
   is (Ok => False, Failure => E);

   function Bad_Sat (E : Error) return SA.Saturation_Result
   is (Ok => False, Failure => E);

   --  1 + 2 delta a_d + delta^2 a_dd. A non-finite value is No_Bracket.
   function Stiffness (Fluid : M.Fluid_Model; T, Rho : Real) return Sc.Result;

   function Stiffness (Fluid : M.Fluid_Model; T, Rho : Real) return Sc.Result
   is
      D  : constant Real := Rho / Fluid.Rho_Red;
      Ar : constant F.Derivs_Result :=
        R.Alphar (Fluid.Residual, D, Fluid.T_Red / T);
      S  : Real;
   begin
      if not Ar.Ok then
         return Sc.Failed (Ar.Failure);
      end if;
      S := 1.0 + 2.0 * D * Ar.Value.A_D + D * D * Ar.Value.A_DD;
      if Ops.Is_Finite (S) then
         return Sc.Success (S);
      end if;
      return Sc.Failed (No_Bracket);
   end Stiffness;

   --  rho_max * exp (-40 ln 2 * I / 512): I = 0 is rho_max, I = 512 is
   --  rho_max * 2^-40.
   function Grid (Rho_Max : Real; I : Natural) return Real
   is (Rho_Max * Ops.Exp (-40.0 * Ops.Ln (2.0) * Real (I) / 512.0));

   function Bisect
     (Fluid : M.Fluid_Model; T, A0, B0, Sa0 : Real) return Sc.Result;

   function Bisect
     (Fluid : M.Fluid_Model; T, A0, B0, Sa0 : Real) return Sc.Result
   is
      A  : Real := A0;
      B  : Real := B0;
      Sa : Real := Sa0;
   begin
      for Step_No in 1 .. 200 loop
         declare
            Mid : constant Real := A + (B - A) * 0.5;
            Sm  : Sc.Result;
         begin
            if abs (B - A) <= 4.0 * Eps * Mid then
               return Sc.Success (Mid);
            end if;
            Sm := Stiffness (Fluid, T, Mid);
            if not Sm.Ok then
               return Sm;
            end if;
            if Sm.Value = 0.0 then
               return Sc.Success (Mid);
            end if;
            if (Sm.Value < 0.0) = (Sa < 0.0) then
               A := Mid;
               Sa := Sm.Value;
            else
               B := Mid;
            end if;
         end;
      end loop;
      return Sc.Failed (No_Convergence_Error ("bisection exceeded 200 steps"));
   end Bisect;

   --  Vapor scans up from the dilute end; liquid scans down from rho_max.
   function One_Spinodal
     (Fluid : M.Fluid_Model; T : Real; Vapor : Boolean) return Sc.Result;

   function One_Spinodal
     (Fluid : M.Fluid_Model; T : Real; Vapor : Boolean) return Sc.Result
   is
      A    : Real := Grid (Fluid.Rho_Max, (if Vapor then 512 else 0));
      Sa_R : constant Sc.Result := Stiffness (Fluid, T, A);
      Sa   : Real;
   begin
      if not Sa_R.Ok then
         return Sa_R;
      end if;
      Sa := Sa_R.Value;
      for I in 1 .. 512 loop
         declare
            B    : constant Real :=
              Grid (Fluid.Rho_Max, (if Vapor then 512 - I else I));
            Sb_R : constant Sc.Result := Stiffness (Fluid, T, B);
            Sb   : Real;
         begin
            if not Sb_R.Ok then
               return Sb_R;
            end if;
            Sb := Sb_R.Value;
            if Sa = 0.0 then
               return Sc.Success (A);
            end if;
            if Sb = 0.0 then
               return Sc.Success (B);
            end if;
            if (Sa < 0.0) /= (Sb < 0.0) then
               return Bisect (Fluid, T, A, B, Sa);
            end if;
            A := B;
            Sa := Sb;
         end;
      end loop;
      return Sc.Failed (No_Bracket);
   end One_Spinodal;

   function Pressure_At
     (Fluid : M.Fluid_Model; T, Rho : Real) return Sc.Result;

   function Pressure_At (Fluid : M.Fluid_Model; T, Rho : Real) return Sc.Result
   is
      D  : constant Real := Rho / Fluid.Rho_Red;
      Ar : constant F.Derivs_Result :=
        R.Alphar (Fluid.Residual, D, Fluid.T_Red / T);
   begin
      if not Ar.Ok then
         return Sc.Failed (Ar.Failure);
      end if;
      return Sc.Success (Rho * Fluid.R * T * (1.0 + D * Ar.Value.A_D));
   end Pressure_At;

   type Gibbs (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Rho, K : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Bisect p (rho) = P on a rising branch. K is delta a_d + a + ln delta.
   function Branch_Root
     (Fluid : M.Fluid_Model; T, P, Lo0, Hi0 : Real) return Gibbs;

   function Branch_Root
     (Fluid : M.Fluid_Model; T, P, Lo0, Hi0 : Real) return Gibbs
   is
      Tau : constant Real := Fluid.T_Red / T;
      Lo  : Real := Lo0;
      Hi  : Real := Hi0;

      function Alphar_At (Rho : Real) return F.Derivs_Result
      is (R.Alphar (Fluid.Residual, Rho / Fluid.Rho_Red, Tau));
   begin
      for Step_No in 1 .. 200 loop
         declare
            Mid : constant Real := Lo + (Hi - Lo) * 0.5;
            Ar  : F.Derivs_Result;
         begin
            if Hi - Lo <= 4.0 * Eps * Mid then
               exit;
            end if;
            Ar := Alphar_At (Mid);
            if not Ar.Ok then
               return (Ok => False, Failure => Ar.Failure);
            end if;
            if Mid * Fluid.R * T * (1.0 + Mid / Fluid.Rho_Red * Ar.Value.A_D)
              < P
            then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      declare
         Rho : constant Real := Lo + (Hi - Lo) * 0.5;
         D   : constant Real := Rho / Fluid.Rho_Red;
         Ar  : constant F.Derivs_Result := Alphar_At (Rho);
      begin
         if not Ar.Ok then
            return (Ok => False, Failure => Ar.Failure);
         end if;
         return
           (Ok  => True,
            Rho => Rho,
            K   => D * Ar.Value.A_D + Ar.Value.A + Ops.Ln (D));
      end;
   end Branch_Root;

   type Bounds (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Lo, Hi : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Pressure_Bounds
     (Fluid : M.Fluid_Model; T, Vapor_Rho, Liquid_Rho : Real) return Bounds;

   function Pressure_Bounds
     (Fluid : M.Fluid_Model; T, Vapor_Rho, Liquid_Rho : Real) return Bounds
   is
      Bottom : constant Sc.Result := Pressure_At (Fluid, T, Liquid_Rho);
      Top    : constant Sc.Result := Pressure_At (Fluid, T, Vapor_Rho);
      Lo, Hi : Real;
   begin
      if not Bottom.Ok then
         return (Ok => False, Failure => Bottom.Failure);
      end if;
      if not Top.Ok then
         return (Ok => False, Failure => Top.Failure);
      end if;
      Lo := (if Bottom.Value > 0.0 then Bottom.Value else 0.0);
      Hi := Top.Value;
      if not (Vapor_Rho < Liquid_Rho and then Lo < Hi) then
         return (Ok => False, Failure => No_Interval);
      end if;
      return (Ok => True, Lo => Lo, Hi => Hi);
   end Pressure_Bounds;

   function Maxwell
     (Fluid : M.Fluid_Model; T, Vapor_Rho, Liquid_Rho : Real)
      return SA.Saturation_Result;

   function Maxwell
     (Fluid : M.Fluid_Model; T, Vapor_Rho, Liquid_Rho : Real)
      return SA.Saturation_Result
   is
      Bracket : constant Bounds :=
        Pressure_Bounds (Fluid, T, Vapor_Rho, Liquid_Rho);
      Lo, Hi  : Real;
      Start_L : Real;
      Start_V : Real;
   begin
      if not Bracket.Ok then
         return Bad_Sat (Bracket.Failure);
      end if;
      Lo := Bracket.Lo;
      Hi := Bracket.Hi;
      Start_L := Fluid.Rho_Max;
      Start_V := 0.0;
      for Step_No in 1 .. 40 loop
         declare
            P   : constant Real := Lo + (Hi - Lo) * 0.5;
            Vap : constant Gibbs := Branch_Root (Fluid, T, P, 0.0, Vapor_Rho);
            Liq : constant Gibbs :=
              Branch_Root (Fluid, T, P, Liquid_Rho, Fluid.Rho_Max);
         begin
            if not Vap.Ok then
               return Bad_Sat (Vap.Failure);
            end if;
            if not Liq.Ok then
               return Bad_Sat (Liq.Failure);
            end if;
            Start_L := Liq.Rho;
            Start_V := Vap.Rho;
            if Liq.K > Vap.K then
               Lo := P;
            else
               Hi := P;
            end if;
         end;
      end loop;
      return SA.Saturation_T (Fluid, T, Start_L, Start_V);
   end Maxwell;

   type Pair is record
      S, G : Real;
   end record;

   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Stiffness and its density slope (4th-order central difference).
   function Critical_Pair
     (Fluid : M.Fluid_Model; D, Tau, H : Real) return Pair_Result;

   function At_Stiffness
     (Fluid : M.Fluid_Model; Tau, X : Real) return Sc.Result
   is (Stiffness (Fluid, Fluid.T_Red / Tau, X * Fluid.Rho_Red));

   function Need (Got : Sc.Result) return Pair_Result
   is (Ok => False, Failure => Got.Failure);

   function Critical_Pair
     (Fluid : M.Fluid_Model; D, Tau, H : Real) return Pair_Result
   is
      Step             : constant Real := H * D;
      Center           : constant Sc.Result := At_Stiffness (Fluid, Tau, D);
      Near_P           : Sc.Result;
      Near_M           : Sc.Result;
      Far_P            : Sc.Result;
      Far_M            : Sc.Result;
      Near, Far, Slope : Real;
   begin
      if not Center.Ok then
         return Need (Center);
      end if;
      Near_P := At_Stiffness (Fluid, Tau, D + Step);
      if not Near_P.Ok then
         return Need (Near_P);
      end if;
      Near_M := At_Stiffness (Fluid, Tau, D - Step);
      if not Near_M.Ok then
         return Need (Near_M);
      end if;
      Far_P := At_Stiffness (Fluid, Tau, D + 2.0 * Step);
      if not Far_P.Ok then
         return Need (Far_P);
      end if;
      Far_M := At_Stiffness (Fluid, Tau, D - 2.0 * Step);
      if not Far_M.Ok then
         return Need (Far_M);
      end if;
      Near := Near_P.Value - Near_M.Value;
      Far := Far_P.Value - Far_M.Value;
      Slope := (8.0 * Near - Far) / (12.0 * Step);
      return (Ok => True, Value => (S => Center.Value, G => Slope));
   end Critical_Pair;

   type Slopes is record
      S_D, G_D, S_T, G_T : Real;
   end record;

   type Slope_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Slopes;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Derivatives
     (Fluid : M.Fluid_Model; D, Tau, H : Real) return Slope_Result;

   function Derivatives
     (Fluid : M.Fluid_Model; D, Tau, H : Real) return Slope_Result
   is
      Hd : constant Real := H * D;
      Ht : constant Real := H * Tau;
      Dp : constant Pair_Result := Critical_Pair (Fluid, D + Hd, Tau, H);
      Dm : Pair_Result;
      Tp : Pair_Result;
      Tm : Pair_Result;
   begin
      if not Dp.Ok then
         return (Ok => False, Failure => Dp.Failure);
      end if;
      Dm := Critical_Pair (Fluid, D - Hd, Tau, H);
      if not Dm.Ok then
         return (Ok => False, Failure => Dm.Failure);
      end if;
      Tp := Critical_Pair (Fluid, D, Tau + Ht, H);
      if not Tp.Ok then
         return (Ok => False, Failure => Tp.Failure);
      end if;
      Tm := Critical_Pair (Fluid, D, Tau - Ht, H);
      if not Tm.Ok then
         return (Ok => False, Failure => Tm.Failure);
      end if;
      return
        (Ok    => True,
         Value =>
           (S_D => (Dp.Value.S - Dm.Value.S) / (2.0 * Hd),
            G_D => (Dp.Value.G - Dm.Value.G) / (2.0 * Hd),
            S_T => (Tp.Value.S - Tm.Value.S) / (2.0 * Ht),
            G_T => (Tp.Value.G - Tm.Value.G) / (2.0 * Ht)));
   end Derivatives;

   type Step_Kind is (Bad, Moved);

   type Step (Kind : Step_Kind := Bad) is record
      case Kind is
         when Bad =>
            Failure : Error;

         when Moved =>
            D, Tau, E : Real;
      end case;
   end record;

   --  One damped Newton step. E is the limited relative step.
   function Apply_Step
     (D, Tau : Real; Center : Pair; Slope : Slopes) return Step;

   function Apply_Step
     (D, Tau : Real; Center : Pair; Slope : Slopes) return Step
   is
      Det               : constant Real :=
        Slope.S_D * Slope.G_T - Slope.S_T * Slope.G_D;
      Step_D            : constant Real :=
        (Slope.S_T * Center.G - Center.S * Slope.G_T) / Det;
      Step_T            : constant Real :=
        (Center.S * Slope.G_D - Slope.S_D * Center.G) / Det;
      Rd, Rt, Size, Lam : Real;
   begin
      if not Ops.Is_Finite (Step_D) or else not Ops.Is_Finite (Step_T) then
         return (Kind => Bad, Failure => No_Critical);
      end if;
      Rd := abs Step_D / D;
      Rt := abs Step_T / Tau;
      Size := (if Rd > Rt then Rd else Rt);
      Lam := (if Size > 0.25 then 0.25 / Size else 1.0);
      return
        (Kind => Moved,
         D    => D + Lam * Step_D,
         Tau  => Tau + Lam * Step_T,
         E    => Lam * Size);
   end Apply_Step;

   function One_Step (Fluid : M.Fluid_Model; D, Tau, H : Real) return Step;

   function One_Step (Fluid : M.Fluid_Model; D, Tau, H : Real) return Step is
      Center : constant Pair_Result := Critical_Pair (Fluid, D, Tau, H);
      Deriv  : Slope_Result;
   begin
      if not Center.Ok then
         return (Kind => Bad, Failure => Center.Failure);
      end if;
      Deriv := Derivatives (Fluid, D, Tau, H);
      if not Deriv.Ok then
         return (Kind => Bad, Failure => Deriv.Failure);
      end if;
      return Apply_Step (D, Tau, Center.Value, Deriv.Value);
   end One_Step;

   function Finish
     (Fluid : M.Fluid_Model; D, Tau : Real; Iterations : Positive)
      return Critical_Result;

   function Finish
     (Fluid : M.Fluid_Model; D, Tau : Real; Iterations : Positive)
      return Critical_Result
   is
      T   : constant Real := Fluid.T_Red / Tau;
      Rho : constant Real := D * Fluid.Rho_Red;
      Ar  : constant F.Derivs_Result := R.Alphar (Fluid.Residual, D, Tau);
      P   : Real;
   begin
      if not Ar.Ok then
         return Bad (Ar.Failure);
      end if;
      P := Rho * Fluid.R * T * (1.0 + D * Ar.Value.A_D);
      if not Ops.Is_Finite (P) then
         return Bad (No_Value_Error ("critical pressure is not finite"));
      end if;
      return
        (Ok    => True,
         Value => (T => T, Rho => Rho, P => P, Iterations => Iterations));
   end Finish;

   function Settled (E, Limit, Prev : Real) return Boolean
   is (E <= 4.0 * Eps or else (E <= Limit and then E >= Prev));

   function Critical_Point
     (Fluid : M.Fluid_Model; T0, Rho0 : Real) return Critical_Result
   is
      Checks : constant array (1 .. 4) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("t0", T0),
         F.Check_Positive ("rho0", Rho0),
         F.Check_Rule
           ("rho0", Rho0 <= Fluid.Rho_Max, "must not exceed rho_max")];
      H      : Real;
      D      : Real;
      Tau    : Real;
      Prev   : Real;
   begin
      for C of Checks loop
         if not C.Ok then
            return Bad (C.Failure);
         end if;
      end loop;
      H := Ops.Exp (0.2 * Ops.Ln (Eps));
      D := Rho0 / Fluid.Rho_Red;
      Tau := Fluid.T_Red / T0;
      Prev := Real'Last;
      for Iterations in 1 .. 100 loop
         declare
            Move : constant Step := One_Step (Fluid, D, Tau, H);
         begin
            if Move.Kind = Bad then
               return Bad (Move.Failure);
            end if;
            if Move.D * Fluid.Rho_Red > Fluid.Rho_Max then
               return Bad (No_Critical);
            end if;
            if Settled (Move.E, H * H, Prev) then
               return Finish (Fluid, Move.D, Move.Tau, Iterations);
            end if;
            D := Move.D;
            Tau := Move.Tau;
            Prev := Move.E;
         end;
      end loop;
      return Bad (No_Critical);
   end Critical_Point;

   function Saturation_T_From_Ancillary
     (Fluid : M.Fluid_Model; Liquid, Vapor : A.Term_Array; T : Real)
      return SA.Saturation_Result
   is
      Rl : constant A.Res.Result :=
        A.Ancillary_Liquid_Density (Liquid, Fluid.T_Crit, Fluid.Rho_Crit, T);
      Rv : A.Res.Result;
   begin
      if not Rl.Ok then
         return Bad_Sat (Rl.Failure);
      end if;
      Rv := A.Ancillary_Vapor_Density (Vapor, Fluid.T_Crit, Fluid.Rho_Crit, T);
      if not Rv.Ok then
         return Bad_Sat (Rv.Failure);
      end if;
      return SA.Saturation_T (Fluid, T, Rl.Value, Rv.Value);
   end Saturation_T_From_Ancillary;

   function Spinodal_Densities
     (Fluid : M.Fluid_Model; T : Real) return Spinodal_Result
   is
      Checks : constant array (1 .. 2) of F.Check_Result :=
        [M.Check (Fluid), F.Check_Positive ("t", T)];
      Vap    : Sc.Result;
      Liq    : Sc.Result;
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      Vap := One_Spinodal (Fluid, T, True);
      if not Vap.Ok then
         return (Ok => False, Failure => Vap.Failure);
      end if;
      Liq := One_Spinodal (Fluid, T, False);
      if not Liq.Ok then
         return (Ok => False, Failure => Liq.Failure);
      end if;
      return (Ok => True, Value => (Vapor => Vap.Value, Liquid => Liq.Value));
   end Spinodal_Densities;

   function Saturation_T_From_Spinodal
     (Fluid : M.Fluid_Model; T : Real) return SA.Saturation_Result
   is
      Checks : constant array (1 .. 3) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("t", T),
         F.Check_Rule ("t", T < Fluid.T_Crit, "must be less than t_crit")];
      Vap    : Sc.Result;
      Liq    : Sc.Result;
   begin
      for C of Checks loop
         if not C.Ok then
            return Bad_Sat (C.Failure);
         end if;
      end loop;
      Vap := One_Spinodal (Fluid, T, True);
      if not Vap.Ok then
         return Bad_Sat (Vap.Failure);
      end if;
      Liq := One_Spinodal (Fluid, T, False);
      if not Liq.Ok then
         return Bad_Sat (Liq.Failure);
      end if;
      return Maxwell (Fluid, T, Vap.Value, Liq.Value);
   end Saturation_T_From_Spinodal;

end Ricemath_Helmholtz.Critical;
