with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Mixture is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Empty_Power  : constant I.Power_Array (1 .. 0) := [];
   Empty_Planck : constant I.Planck_Array (1 .. 0) := [];

   --  A value and its derivatives with respect to x_i and x_j.
   type Pair_Term is record
      V, Di, Dj : Real;
   end record;

   Zero_Term : constant Pair_Term := (0.0, 0.0, 0.0);

   function Pass
     (C : F.Check_Result; Status : out F.Check_Result) return Boolean;

   function Pair_Count (N : Natural) return Natural;

   function Check_Fractions (X : Real_Array) return F.Check_Result;

   function Check_Point (Dens, Tau : Real) return F.Check_Result;

   function Gerg_Pair_Term (Xi, Xj, Beta, Gamma, Y : Real) return Pair_Term;

   procedure Reduce
     (X       : Real_Array;
      Pure    : Pure_Array;
      Gerg    : Boolean;
      Gp      : Gerg_Pair_Array;
      Lp      : Lj_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result);

   function Check_Reduce_Inputs
     (X       : Real_Array;
      Pure    : Pure_Array;
      Count   : Natural;
      Dt_Dx   : Real_Array;
      Drho_Dx : Real_Array) return F.Check_Result;

   function Reduce_Finite
     (T, Rho_R : Real; Dt_Dx, Drho_Dx : Real_Array) return Boolean;

   function Check_Alpha_Inputs
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Dens, Tau   : Real;
      Ideal_Dx    : Real_Array;
      Residual_Dx : Real_Array) return F.Check_Result;

   function Scale (D : F.Derivs; W : Real) return F.Derivs;

   function To_Result (D : F.Derivs_Result) return F.Check_Result;

   function Second_Power (D : Natural; Dens : Real) return Real;

   function Gerg_One (T : Gerg_Term; Dens, Tau : Real) return F.Derivs;

   function Check_Gerg (T : Gerg_Term) return F.Check_Result;

   function Gerg_Terms
     (Terms : Gerg_Access; Dens, Tau : Real) return F.Derivs_Result;

   function Slopes_Finite (V : Real_Array) return F.Check_Result;

   procedure Add_Departure
     (X         : Real_Array;
      Pairs     : Departure_Array;
      Dens, Tau : Real;
      Dx        : in out Real_Array;
      Sum       : out F.Derivs;
      Status    : out F.Check_Result);

   --  Status := C, and True when the check passed.
   function Pass
     (C : F.Check_Result; Status : out F.Check_Result) return Boolean is
   begin
      Status := C;
      return C.Ok;
   end Pass;

   function Pair_Count (N : Natural) return Natural
   is (if N = 0 then 0 else N * (N - 1) / 2);

   function Check_Fractions (X : Real_Array) return F.Check_Result is
      Sum       : Real := 0.0;
      Floor     : constant Real := 64.0 * Real'Model_Epsilon;
      Tolerance : constant Real :=
        (if Floor > 1.0E-10 then Floor else 1.0E-10);
   begin
      for V of X loop
         declare
            C : constant F.Check_Result := F.Check_Non_Negative ("x", V);
         begin
            if not C.Ok then
               return C;
            end if;
         end;
         Sum := Sum + V;
      end loop;
      return F.Check_Rule ("x", abs (Sum - 1.0) <= Tolerance, "must sum to 1");
   end Check_Fractions;

   function Check_Point (Dens, Tau : Real) return F.Check_Result is
      D : constant F.Check_Result := F.Check_Non_Negative ("delta", Dens);
   begin
      if not D.Ok then
         return D;
      end if;
      return F.Check_Positive ("tau", Tau);
   end Check_Point;

   function Gerg_Pair_Term (Xi, Xj, Beta, Gamma, Y : Real) return Pair_Term is
      B2  : constant Real := Beta * Beta;
      Den : constant Real := B2 * Xi + Xj;
   begin
      if Den <= 0.0 then
         return Zero_Term;
      end if;
      declare
         C  : constant Real := 2.0 * Beta * Gamma * Y;
         Q  : constant Real := Xi * Xj * (Xi + Xj) / Den;
         Di : constant Real := (Xj * (2.0 * Xi + Xj) - Q * B2) / Den;
         Dj : constant Real := (Xi * (Xi + 2.0 * Xj) - Q) / Den;
      begin
         return (C * Q, C * Di, C * Dj);
      end;
   end Gerg_Pair_Term;

   --  The sum shared by both methods, for T_r and v = 1 / rho_r. The pure
   --  part is x^2 Y when Gerg, else x Y.
   procedure Reduce
     (X       : Real_Array;
      Pure    : Pure_Array;
      Gerg    : Boolean;
      Gp      : Gerg_Pair_Array;
      Lp      : Lj_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result)
   is
      N     : constant Natural := X'Length;
      Count : constant Natural := (if Gerg then Gp'Length else Lp'Length);
      T     : Real := 0.0;
      V     : Real := 0.0;
      K     : Natural := 0;
      Rho_R : Real;
      Third : constant Real := 1.0 / 3.0;
   begin
      Value := (0.0, 0.0);
      Dt_Dx := [others => 0.0];
      Drho_Dx := [others => 0.0];
      Status := Check_Reduce_Inputs (X, Pure, Count, Dt_Dx, Drho_Dx);
      if not Status.Ok then
         return;
      end if;
      for A in 1 .. N loop
         declare
            Xi     : constant Real := X (X'First + A - 1);
            C      : constant Pure_Critical := Pure (Pure'First + A - 1);
            Vc     : constant Real := 1.0 / C.Rho_C;
            Weight : constant Real := (if Gerg then Xi * Xi else Xi);
            Slope  : constant Real := (if Gerg then 2.0 * Xi else 1.0);
         begin
            T := T + Weight * C.T_C;
            V := V + Weight * Vc;
            Dt_Dx (Dt_Dx'First + A - 1) := Slope * C.T_C;
            Drho_Dx (Drho_Dx'First + A - 1) := Slope * Vc;
         end;
      end loop;
      for A in 1 .. N loop
         for B in A + 1 .. N loop
            declare
               Xi     : constant Real := X (X'First + A - 1);
               Xj     : constant Real := X (X'First + B - 1);
               Ci     : constant Pure_Critical := Pure (Pure'First + A - 1);
               Cj     : constant Pure_Critical := Pure (Pure'First + B - 1);
               Pt, Pv : Pair_Term;
            begin
               if Gerg then
                  declare
                     P   : constant Gerg_Pair := Gp (Gp'First + K);
                     Tij : constant Real := Ops.Sqrt (Ci.T_C * Cj.T_C);
                     S   : constant Real :=
                       Ops.Pow_F (1.0 / Ci.Rho_C, Third)
                       + Ops.Pow_F (1.0 / Cj.Rho_C, Third);
                     Vij : constant Real := 0.125 * S * S * S;
                  begin
                     Pt := Gerg_Pair_Term (Xi, Xj, P.Beta_T, P.Gamma_T, Tij);
                     Pv := Gerg_Pair_Term (Xi, Xj, P.Beta_V, P.Gamma_V, Vij);
                  end;
               else
                  declare
                     P : constant Lj_Pair := Lp (Lp'First + K);
                  begin
                     Pt := (Xi * Xj * P.Zeta_T, Xj * P.Zeta_T, Xi * P.Zeta_T);
                     Pv := (Xi * Xj * P.Zeta_V, Xj * P.Zeta_V, Xi * P.Zeta_V);
                  end;
               end if;
               K := K + 1;
               T := T + Pt.V;
               V := V + Pv.V;
               Dt_Dx (Dt_Dx'First + A - 1) :=
                 Dt_Dx (Dt_Dx'First + A - 1) + Pt.Di;
               Dt_Dx (Dt_Dx'First + B - 1) :=
                 Dt_Dx (Dt_Dx'First + B - 1) + Pt.Dj;
               Drho_Dx (Drho_Dx'First + A - 1) :=
                 Drho_Dx (Drho_Dx'First + A - 1) + Pv.Di;
               Drho_Dx (Drho_Dx'First + B - 1) :=
                 Drho_Dx (Drho_Dx'First + B - 1) + Pv.Dj;
            end;
         end loop;
      end loop;
      Rho_R := 1.0 / V;
      --  Drho_Dx holds dv/dx until here.
      for D of Drho_Dx loop
         D := -(D * Rho_R * Rho_R);
      end loop;
      if Reduce_Finite (T, Rho_R, Dt_Dx, Drho_Dx) then
         Value := (T, Rho_R);
         Status := (Ok => True);
      else
         Status :=
           (Ok      => False,
            Failure =>
              No_Value_Error
                ("the reducing values are not finite and positive"));
      end if;
   end Reduce;

   procedure Reducing_Gerg
     (X       : Real_Array;
      Pure    : Pure_Array;
      Pairs   : Gerg_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result)
   is
      No_Lj : constant Lj_Pair_Array (1 .. 0) := [];
   begin
      for P of Pairs loop
         if not Pass (F.Check_Positive ("beta_t", P.Beta_T), Status)
           or else not Pass (F.Check_Positive ("gamma_t", P.Gamma_T), Status)
           or else not Pass (F.Check_Positive ("beta_v", P.Beta_V), Status)
           or else not Pass (F.Check_Positive ("gamma_v", P.Gamma_V), Status)
         then
            Value := (0.0, 0.0);
            Dt_Dx := [others => 0.0];
            Drho_Dx := [others => 0.0];
            return;
         end if;
      end loop;
      Reduce (X, Pure, True, Pairs, No_Lj, Dt_Dx, Drho_Dx, Value, Status);
   end Reducing_Gerg;

   procedure Reducing_Lj
     (X       : Real_Array;
      Pure    : Pure_Array;
      Pairs   : Lj_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result)
   is
      No_Gerg : constant Gerg_Pair_Array (1 .. 0) := [];
   begin
      for P of Pairs loop
         if not Pass (F.Check_Finite ("zeta_t", P.Zeta_T), Status)
           or else not Pass (F.Check_Finite ("zeta_v", P.Zeta_V), Status)
         then
            Value := (0.0, 0.0);
            Dt_Dx := [others => 0.0];
            Drho_Dx := [others => 0.0];
            return;
         end if;
      end loop;
      Reduce (X, Pure, False, No_Gerg, Pairs, Dt_Dx, Drho_Dx, Value, Status);
   end Reducing_Lj;

   function Check_Reduce_Inputs
     (X       : Real_Array;
      Pure    : Pure_Array;
      Count   : Natural;
      Dt_Dx   : Real_Array;
      Drho_Dx : Real_Array) return F.Check_Result
   is
      N      : constant Natural := X'Length;
      Per    : constant String := "needs one entry per component";
      Status : F.Check_Result;
   begin
      if not Pass (F.Check_Rule ("pure", Pure'Length = N, Per), Status)
        or else not Pass
                      (F.Check_Rule
                         ("pairs",
                          Count = Pair_Count (N),
                          "needs n (n - 1) / 2 entries"),
                       Status)
        or else not Pass
                      (F.Check_Rule ("dt_dx", Dt_Dx'Length = N, Per), Status)
        or else not Pass
                      (F.Check_Rule ("drho_dx", Drho_Dx'Length = N, Per),
                       Status)
        or else not Pass (Check_Fractions (X), Status)
      then
         return Status;
      end if;
      for C of Pure loop
         if not Pass (F.Check_Positive ("t_c", C.T_C), Status)
           or else not Pass (F.Check_Positive ("rho_c", C.Rho_C), Status)
         then
            return Status;
         end if;
      end loop;
      return (Ok => True);
   end Check_Reduce_Inputs;

   function Reduce_Finite
     (T, Rho_R : Real; Dt_Dx, Drho_Dx : Real_Array) return Boolean
   is
      Good : Boolean :=
        Ops.Is_Finite (T)
        and then T > 0.0
        and then Ops.Is_Finite (Rho_R)
        and then Rho_R > 0.0;
   begin
      for D of Dt_Dx loop
         Good := Good and then Ops.Is_Finite (D);
      end loop;
      for D of Drho_Dx loop
         Good := Good and then Ops.Is_Finite (D);
      end loop;
      return Good;
   end Reduce_Finite;

   function Check_Alpha_Inputs
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Dens, Tau   : Real;
      Ideal_Dx    : Real_Array;
      Residual_Dx : Real_Array) return F.Check_Result
   is
      N      : constant Natural := X'Length;
      Per    : constant String := "needs one entry per component";
      Status : F.Check_Result;
   begin
      if not Pass
               (F.Check_Rule ("components", Components'Length = N, Per),
                Status)
        or else not Pass
                      (F.Check_Rule ("ideal_dx", Ideal_Dx'Length = N, Per),
                       Status)
        or else not Pass
                      (F.Check_Rule
                         ("residual_dx", Residual_Dx'Length = N, Per),
                       Status)
        or else not Pass (Check_Fractions (X), Status)
        or else not Pass (F.Check_Positive ("t_r", Red.T_R), Status)
        or else not Pass (F.Check_Positive ("rho_r", Red.Rho_R), Status)
        or else not Pass (F.Check_Positive ("delta", Dens), Status)
        or else not Pass (F.Check_Positive ("tau", Tau), Status)
      then
         return Status;
      end if;
      return (Ok => True);
   end Check_Alpha_Inputs;

   function Scale (D : F.Derivs; W : Real) return F.Derivs
   is (A    => W * D.A,
       A_D  => W * D.A_D,
       A_T  => W * D.A_T,
       A_DD => W * D.A_DD,
       A_DT => W * D.A_DT,
       A_TT => W * D.A_TT);

   function To_Result (D : F.Derivs_Result) return F.Check_Result
   is (if D.Ok then (Ok => True) else (Ok => False, Failure => D.Failure));

   --  d (d - 1) delta^(d - 2), or 0 for d < 2.
   function Second_Power (D : Natural; Dens : Real) return Real
   is (if D >= 2
       then Real (D) * Real (D - 1) * Ops.Powi (Dens, D - 2)
       else 0.0);

   function Gerg_One (T : Gerg_Term; Dens, Tau : Real) return F.Derivs is
      De  : constant Real := Dens - T.Epsilon;
      Eta : constant Real := T.Eta;
      --  W is the delta derivative of the exponent.
      W   : constant Real := -(2.0 * Eta * De) - T.Beta;
      C   : constant Real :=
        T.N
        * Ops.Pow_F (Tau, T.T)
        * Ops.Exp (-(Eta * De * De) - T.Beta * (Dens - T.Gamma));
      D   : constant Real := Real (T.D);
      Dd  : constant Real := Ops.Powi (Dens, T.D);
      Dd1 : constant Real := Ops.Powi (Dens, T.D - 1);
      A   : constant Real := C * Dd;
      A_D : constant Real := C * (D * Dd1 + Dd * W);
   begin
      return
        (A    => A,
         A_D  => A_D,
         A_T  => T.T * A / Tau,
         A_DD =>
           C
           * (Second_Power (T.D, Dens)
              + 2.0 * D * Dd1 * W
              + Dd * (W * W - 2.0 * Eta)),
         A_DT => T.T * A_D / Tau,
         A_TT => T.T * (T.T - 1.0) * A / (Tau * Tau));
   end Gerg_One;

   function Check_Gerg (T : Gerg_Term) return F.Check_Result is
      C : F.Check_Result := F.Check_Finite ("n", T.N);
   begin
      if C.Ok then
         C := F.Check_Rule ("d", T.D in 1 .. 64, "must be in 1..=64");
      end if;
      if C.Ok then
         C := F.Check_Finite ("t", T.T);
      end if;
      if C.Ok then
         C := F.Check_Non_Negative ("eta", T.Eta);
      end if;
      if C.Ok then
         C := F.Check_Finite ("epsilon", T.Epsilon);
      end if;
      if C.Ok then
         C := F.Check_Non_Negative ("beta", T.Beta);
      end if;
      if C.Ok then
         C := F.Check_Finite ("gamma", T.Gamma);
      end if;
      return C;
   end Check_Gerg;

   function Gerg_Terms
     (Terms : Gerg_Access; Dens, Tau : Real) return F.Derivs_Result
   is
      Sum : F.Derivs := F.Zero;
      C   : F.Check_Result := (Ok => True);
   begin
      if Terms /= null then
         for T of Terms.all loop
            C := Check_Gerg (T);
            if not C.Ok then
               return (Ok => False, Failure => C.Failure);
            end if;
         end loop;
      end if;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      if Terms /= null then
         for T of Terms.all loop
            Sum := F.Plus (Sum, Gerg_One (T, Dens, Tau));
         end loop;
      end if;
      return F.Finite (Sum);
   end Gerg_Terms;

   function Slopes_Finite (V : Real_Array) return F.Check_Result is
   begin
      for D of V loop
         if not Ops.Is_Finite (D) then
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error ("a composition derivative is not finite"));
         end if;
      end loop;
      return (Ok => True);
   end Slopes_Finite;

   --  Adds the departure to Dx, and gives the sum.
   procedure Add_Departure
     (X         : Real_Array;
      Pairs     : Departure_Array;
      Dens, Tau : Real;
      Dx        : in out Real_Array;
      Sum       : out F.Derivs;
      Status    : out F.Check_Result)
   is
      N : constant Natural := X'Length;
      K : Natural := 0;
   begin
      Sum := F.Zero;
      Status := (Ok => True);
      if not Pass
               (F.Check_Rule
                  ("pairs",
                   Pairs'Length = Pair_Count (N),
                   "needs n (n - 1) / 2 entries"),
                Status)
      then
         return;
      end if;
      for A in 1 .. N loop
         for B in A + 1 .. N loop
            declare
               Xi   : constant Real := X (X'First + A - 1);
               Xj   : constant Real := X (X'First + B - 1);
               P    : constant Departure_Pair := Pairs (Pairs'First + K);
               Pw   : F.Derivs_Result;
               Ge   : F.Derivs_Result;
               Part : F.Derivs;
               W    : Real;
            begin
               K := K + 1;
               if not Pass (F.Check_Finite ("f", P.Factor), Status) then
                  return;
               end if;
               Pw := R.Power_Terms (P.Power, Dens, Tau);
               if not Pass (To_Result (Pw), Status) then
                  return;
               end if;
               Ge := Gerg_Terms (P.Gerg, Dens, Tau);
               if not Pass (To_Result (Ge), Status) then
                  return;
               end if;
               Part := F.Plus (Pw.Value, Ge.Value);
               Dx (Dx'First + A - 1) :=
                 Dx (Dx'First + A - 1) + Xj * P.Factor * Part.A;
               Dx (Dx'First + B - 1) :=
                 Dx (Dx'First + B - 1) + Xi * P.Factor * Part.A;
               W := Xi * Xj * P.Factor;
               Sum := F.Plus (Sum, Scale (Part, W));
            end;
         end loop;
      end loop;
      declare
         Fin : constant F.Derivs_Result := F.Finite (Sum);
      begin
         if Pass (To_Result (Fin), Status) then
            Sum := Fin.Value;
         end if;
      end;
   end Add_Departure;

   procedure Departure
     (X         : Real_Array;
      Pairs     : Departure_Array;
      Dens, Tau : Real;
      Dx        : out Real_Array;
      Value     : out F.Derivs;
      Status    : out F.Check_Result) is
   begin
      Dx := [others => 0.0];
      Value := F.Zero;
      if not Pass
               (F.Check_Rule
                  ("dx",
                   Dx'Length = X'Length,
                   "needs one entry per component"),
                Status)
        or else not Pass (Check_Fractions (X), Status)
        or else not Pass (Check_Point (Dens, Tau), Status)
      then
         return;
      end if;
      Add_Departure (X, Pairs, Dens, Tau, Dx, Value, Status);
      if Status.Ok then
         Status := Slopes_Finite (Dx);
      end if;
   end Departure;

   procedure Mixture_Alpha
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Dens, Tau   : Real;
      Ideal_Dx    : out Real_Array;
      Residual_Dx : out Real_Array;
      Value       : out Alpha;
      Status      : out F.Check_Result)
   is
      N        : constant Natural := X'Length;
      Ideal    : F.Derivs := F.Zero;
      Residual : F.Derivs := F.Zero;
      Big      : constant Real := Real'Last;
   begin
      Value := (F.Zero, F.Zero);
      Ideal_Dx := [others => 0.0];
      Residual_Dx := [others => 0.0];
      Status :=
        Check_Alpha_Inputs
          (X, Components, Red, Dens, Tau, Ideal_Dx, Residual_Dx);
      if not Status.Ok then
         return;
      end if;
      for A in 1 .. N loop
         declare
            Xi : constant Real := X (X'First + A - 1);
            C  : constant Component := Components (Components'First + A - 1);
         begin
            if not Pass (F.Check_Positive ("t_c", C.Critical.T_C), Status)
              or else not Pass
                            (F.Check_Positive ("rho_c", C.Critical.Rho_C),
                             Status)
            then
               return;
            end if;
            declare
               S    : constant Real := Red.Rho_R / C.Critical.Rho_C;
               Rt   : constant Real := C.Critical.T_C / Red.T_R;
               Pure : constant I.Derivs_Result :=
                 I.Alpha0
                   (C.A1,
                    C.A2,
                    C.C,
                    (if C.Ideal_Power = null
                     then Empty_Power
                     else C.Ideal_Power.all),
                    (if C.Ideal_Planck = null
                     then Empty_Planck
                     else C.Ideal_Planck.all),
                    Dens * S,
                    Tau * Rt);
               Res  : constant F.Derivs_Result :=
                 R.Alphar (C.Residual, Dens, Tau);
               Ln_X : Real;
               Mix  : Real;
            begin
               if not Pure.Ok then
                  Status := (Ok => False, Failure => Pure.Failure);
                  return;
               end if;
               if not Pass (To_Result (Res), Status) then
                  return;
               end if;
               Ln_X := (if Xi > 0.0 then Ops.Ln (Xi) else -(Big + Big));
               Ideal_Dx (Ideal_Dx'First + A - 1) := Pure.Value.A + Ln_X + 1.0;
               Residual_Dx (Residual_Dx'First + A - 1) := Res.Value.A;
               Mix := (if Xi > 0.0 then Xi * Ln_X else 0.0);
               Ideal :=
                 F.Plus
                   (Ideal,
                    (A    => Xi * Pure.Value.A + Mix,
                     A_D  => Xi * Pure.Value.A_D * S,
                     A_T  => Xi * Pure.Value.A_T * Rt,
                     A_DD => Xi * Pure.Value.A_DD * S * S,
                     A_DT => Xi * Pure.Value.A_DT * S * Rt,
                     A_TT => Xi * Pure.Value.A_TT * Rt * Rt));
               Residual := F.Plus (Residual, Scale (Res.Value, Xi));
            end;
         end;
      end loop;
      declare
         Fi : constant F.Derivs_Result := F.Finite (Ideal);
         Fr : constant F.Derivs_Result := F.Finite (Residual);
      begin
         if not Pass (To_Result (Fi), Status)
           or else not Pass (To_Result (Fr), Status)
         then
            return;
         end if;
         Value := (Fi.Value, Fr.Value);
         Status := (Ok => True);
      end;
   end Mixture_Alpha;

   procedure Mixture_Alpha_Departure
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Pairs       : Departure_Array;
      Dens, Tau   : Real;
      Ideal_Dx    : out Real_Array;
      Residual_Dx : out Real_Array;
      Value       : out Alpha;
      Status      : out F.Check_Result)
   is
      Sum : F.Derivs;
   begin
      Mixture_Alpha
        (X, Components, Red, Dens, Tau, Ideal_Dx, Residual_Dx, Value, Status);
      if not Status.Ok then
         return;
      end if;
      Add_Departure (X, Pairs, Dens, Tau, Residual_Dx, Sum, Status);
      if not Status.Ok then
         return;
      end if;
      Status := Slopes_Finite (Residual_Dx);
      if not Status.Ok then
         return;
      end if;
      declare
         Fr : constant F.Derivs_Result :=
           F.Finite (F.Plus (Value.Residual, Sum));
      begin
         if Pass (To_Result (Fr), Status) then
            Value.Residual := Fr.Value;
         end if;
      end;
   end Mixture_Alpha_Departure;

end Ricemath_Helmholtz.Mixture;
