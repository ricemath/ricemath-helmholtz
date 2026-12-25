with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Residual is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   use type F.Power_Access;
   use type F.Gauss_Access;
   use type F.Nonanalytic_Access;

   --  Delta^b and its derivatives (the Rust DeltaB).
   type Delta_B is record
      Db, B_D, B_Dd, B_T, B_Tt, B_Dt : Real;
   end record;

   type Delta_B_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Delta_B;

         when False =>
            null;
      end case;
   end record;

   function Check_Point (Dens, Tau : Real) return F.Check_Result;

   function Power_One (T : F.Power_Term; Dens, Tau : Real) return F.Derivs;

   function Gauss_One (T : F.Gauss_Term; Dens, Tau : Real) return F.Derivs;

   function Make_Delta_B
     (T : F.Nonanalytic_Term; Dens, Tau : Real) return Delta_B_Result;

   function Nonanalytic_One
     (T : F.Nonanalytic_Term; Dens, Tau : Real) return F.Derivs_Result;

   function Fail (C : F.Check_Result) return F.Derivs_Result
   is (Ok => False, Failure => C.Failure);

   --  delta finite and >= 0, then tau finite and > 0.
   function Check_Point (Dens, Tau : Real) return F.Check_Result is
      D : constant F.Check_Result := F.Check_Non_Negative ("delta", Dens);
   begin
      if not D.Ok then
         return D;
      end if;
      return F.Check_Positive ("tau", Tau);
   end Check_Point;

   function Real_Of (K : Natural) return Real
   is (Real (K));

   --  d (d - 1) delta^(d - 2), or 0 for d < 2.
   function Second_Power (D : Natural; Dens : Real) return Real
   is (if D >= 2
       then Real_Of (D) * Real_Of (D - 1) * Ops.Powi (Dens, D - 2)
       else 0.0);

   function Power_One (T : F.Power_Term; Dens, Tau : Real) return F.Derivs is
      G, H                   : Real := 0.0;
      E                      : Real := 1.0;
      D                      : constant Real := Real_Of (T.D);
      Dd                     : constant Real := Ops.Powi (Dens, T.D);
      Dd1                    : constant Real := Ops.Powi (Dens, T.D - 1);
      C, Shift, A, A_D, A_Dd : Real;
   begin
      if T.L /= 0 then
         declare
            L  : constant Real := Real_Of (T.L);
            Dl : constant Real := T.Gamma * Ops.Powi (Dens, T.L);
         begin
            G := L * Dl;
            H := L * T.Gamma * Ops.Powi (Dens, T.L - 1);
            E := Ops.Exp (-Dl);
         end;
      end if;
      C := T.N * Ops.Pow_F (Tau, T.T) * E;
      A := C * Dd;
      A_D := C * (D * Dd1 - Dd * H);
      Shift := 2.0 * D - 1.0 + Real_Of (T.L);
      A_Dd := C * (Second_Power (T.D, Dens) + Dd1 * H * (G - Shift));
      return
        (A    => A,
         A_D  => A_D,
         A_T  => T.T * A / Tau,
         A_DD => A_Dd,
         A_DT => T.T * A_D / Tau,
         A_TT => T.T * (T.T - 1.0) * A / (Tau * Tau));
   end Power_One;

   function Gauss_One (T : F.Gauss_Term; Dens, Tau : Real) return F.Derivs is
      De   : constant Real := Dens - T.Epsilon;
      Tg   : constant Real := Tau - T.Gamma;
      Eta  : constant Real := T.Eta;
      C    : constant Real :=
        T.N
        * Ops.Pow_F (Tau, T.T)
        * Ops.Exp (-(Eta * De * De) - T.Beta * Tg * Tg);
      D    : constant Real := Real_Of (T.D);
      Dd   : constant Real := Ops.Powi (Dens, T.D);
      Dd1  : constant Real := Ops.Powi (Dens, T.D - 1);
      A    : constant Real := C * Dd;
      A_D  : constant Real := C * (D * Dd1 - 2.0 * Eta * De * Dd);
      A_Dd : constant Real :=
        C
        * (Second_Power (T.D, Dens)
           - 4.0 * Eta * D * De * Dd1
           + (4.0 * Eta * Eta * De * De - 2.0 * Eta) * Dd);
      Fx   : constant Real := T.T / Tau - 2.0 * T.Beta * Tg;
   begin
      return
        (A    => A,
         A_D  => A_D,
         A_T  => A * Fx,
         A_DD => A_Dd,
         A_DT => A_D * Fx,
         A_TT => A * (Fx * Fx - T.T / (Tau * Tau) - 2.0 * T.Beta));
   end Gauss_One;

   function Power_Terms
     (Terms : F.Power_Access; Dens, Tau : Real) return F.Derivs_Result
   is
      C   : F.Check_Result := F.Check_Power (Terms);
      Sum : F.Derivs := F.Zero;
   begin
      if not C.Ok then
         return Fail (C);
      end if;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return Fail (C);
      end if;
      if Terms /= null then
         for T of Terms.all loop
            Sum := F.Plus (Sum, Power_One (T, Dens, Tau));
         end loop;
      end if;
      return F.Finite (Sum);
   end Power_Terms;

   function Gauss_Terms
     (Terms : F.Gauss_Access; Dens, Tau : Real) return F.Derivs_Result
   is
      C   : F.Check_Result := F.Check_Gauss (Terms);
      Sum : F.Derivs := F.Zero;
   begin
      if not C.Ok then
         return Fail (C);
      end if;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return Fail (C);
      end if;
      if Terms /= null then
         for T of Terms.all loop
            Sum := F.Plus (Sum, Gauss_One (T, Dens, Tau));
         end loop;
      end if;
      return F.Finite (Sum);
   end Gauss_Terms;

   function Double_Exp_Terms
     (Terms : Double_Exp_Array; Dens, Tau : Real) return F.Derivs_Result
   is
      C   : F.Check_Result := F.Check_Rule ("n", True, "");
      Sum : F.Derivs := F.Zero;
   begin
      for T of Terms loop
         C := F.Check_Finite ("n", T.N);
         if C.Ok then
            C := F.Check_Rule ("d", T.D in 1 .. 64, "must be in 1..=64");
         end if;
         if C.Ok then
            C := F.Check_Finite ("t", T.T);
         end if;
         if C.Ok then
            C := F.Check_Rule ("ld", T.Ld in 1 .. 64, "must be in 1..=64");
         end if;
         if C.Ok then
            C := F.Check_Positive ("gd", T.Gd);
         end if;
         if C.Ok then
            C := F.Check_Rule ("lt", T.Lt > 0, "must be greater than 0");
         end if;
         if C.Ok then
            C := F.Check_Positive ("gt", T.Gt);
         end if;
         if not C.Ok then
            return Fail (C);
         end if;
      end loop;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return Fail (C);
      end if;
      for T of Terms loop
         declare
            P    : constant F.Derivs :=
              Power_One
                ((N => T.N, D => T.D, T => 0.0, L => T.Ld, Gamma => T.Gd),
                 Dens,
                 Tau);
            Lt   : constant Real := Real_Of (T.Lt);
            G    : constant Real :=
              Ops.Pow_F (Tau, T.T) * Ops.Exp (-T.Gt * Ops.Pow_F (Tau, Lt));
            U    : constant Real :=
              T.T / Tau - T.Gt * Lt * Ops.Pow_F (Tau, Lt - 1.0);
            G_T  : constant Real := G * U;
            G_Tt : constant Real :=
              G
              * (U
                 * U
                 - T.T / (Tau * Tau)
                 - T.Gt * Lt * (Lt - 1.0) * Ops.Pow_F (Tau, Lt - 2.0));
         begin
            Sum :=
              F.Plus
                (Sum,
                 (A    => P.A * G,
                  A_D  => P.A_D * G,
                  A_T  => P.A * G_T,
                  A_DD => P.A_DD * G,
                  A_DT => P.A_D * G_T,
                  A_TT => P.A * G_Tt));
         end;
      end loop;
      return F.Finite (Sum);
   end Double_Exp_Terms;

   function Make_Delta_B
     (T : F.Nonanalytic_Term; Dens, Tau : Real) return Delta_B_Result
   is
      A     : constant Real := T.A;
      B     : constant Real := T.B;
      Beta  : constant Real := T.Beta;
      Big_A : constant Real := T.Big_A;
      Big_B : constant Real := T.Big_B;
      Dm    : constant Real := Dens - 1.0;
      U     : constant Real := Dm * Dm;
      E1    : constant Real := 0.5 / Beta;
      Ue1   : constant Real := Ops.Pow_F (U, E1);
      Ue1m1 : constant Real := Ops.Pow_F (U, E1 - 1.0);
      Ua1   : constant Real := Ops.Pow_F (U, A - 1.0);
      Theta : constant Real := (1.0 - Tau) + Big_A * Ue1;
      Dl    : constant Real := Theta * Theta + Big_B * U * Ua1;
   begin
      if Dl <= 0.0 then
         return (Ok => False);
      end if;
      declare
         P     : constant Real :=
           Big_A * Theta * (2.0 / Beta) * Ue1m1 + 2.0 * Big_B * A * Ua1;
         Dl_D  : constant Real := Dm * P;
         Dl_Dd : constant Real :=
           P
           + 4.0 * Big_B * A * (A - 1.0) * Ua1
           + 2.0
             * Big_A
             * Big_A
             / (Beta * Beta)
             * Ops.Pow_F (U, 2.0 * E1 - 1.0)
           + Big_A * Theta * (4.0 / Beta) * (E1 - 1.0) * Ue1m1;
         Db    : constant Real := Ops.Pow_F (Dl, B);
         Db1   : constant Real := Db / Dl;
         Db2   : constant Real := Db1 / Dl;
         Bm1   : constant Real := B - 1.0;
      begin
         return
           (Ok    => True,
            Value =>
              (Db   => Db,
               B_D  => B * Db1 * Dl_D,
               B_Dd => B * (Db1 * Dl_Dd + Bm1 * Db2 * Dl_D * Dl_D),
               B_T  => -2.0 * Theta * B * Db1,
               B_Tt => 2.0 * B * Db1 + 4.0 * Theta * Theta * B * Bm1 * Db2,
               B_Dt =>
                 -(Big_A * B * (2.0 / Beta) * Db1 * Dm * Ue1m1)
                 - 2.0 * Theta * B * Bm1 * Db2 * Dl_D));
      end;
   end Make_Delta_B;

   function Nonanalytic_One
     (T : F.Nonanalytic_Term; Dens, Tau : Real) return F.Derivs_Result
   is
      X : constant Delta_B_Result := Make_Delta_B (T, Dens, Tau);
   begin
      if not X.Ok then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error
                ("Delta = 0 (delta = 1 and tau = 1): "
                 & "the second derivatives are infinite"));
      end if;
      declare
         V       : Delta_B renames X.Value;
         C       : constant Real := T.Big_C;
         D       : constant Real := T.Big_D;
         N       : constant Real := T.N;
         Dm      : constant Real := Dens - 1.0;
         U       : constant Real := Dm * Dm;
         Tm      : constant Real := Tau - 1.0;
         Psi     : constant Real := Ops.Exp (-(C * U) - D * Tm * Tm);
         Psi_D   : constant Real := -2.0 * C * Dm * Psi;
         Psi_Dd  : constant Real := (2.0 * C * U - 1.0) * 2.0 * C * Psi;
         Psi_T   : constant Real := -2.0 * D * Tm * Psi;
         Psi_Tt  : constant Real := (2.0 * D * Tm * Tm - 1.0) * 2.0 * D * Psi;
         Psi_Mix : constant Real := 4.0 * C * D * Dm * Tm * Psi;
         Db      : constant Real := V.Db;
      begin
         return
           (Ok    => True,
            Value =>
              (A    => N * Db * Dens * Psi,
               A_D  => N * (Db * (Psi + Dens * Psi_D) + V.B_D * Dens * Psi),
               A_T  => N * Dens * (V.B_T * Psi + Db * Psi_T),
               A_DD =>
                 N
                 * (Db
                    * (2.0 * Psi_D + Dens * Psi_Dd)
                    + 2.0 * V.B_D * (Psi + Dens * Psi_D)
                    + V.B_Dd * Dens * Psi),
               A_DT =>
                 N
                 * (Db
                    * (Psi_T + Dens * Psi_Mix)
                    + Dens * V.B_D * Psi_T
                    + V.B_T * (Psi + Dens * Psi_D)
                    + V.B_Dt * Dens * Psi),
               A_TT =>
                 N
                 * Dens
                 * (V.B_Tt * Psi + 2.0 * V.B_T * Psi_T + Db * Psi_Tt)));
      end;
   end Nonanalytic_One;

   function Nonanalytic_Terms
     (Terms : F.Nonanalytic_Access; Dens, Tau : Real) return F.Derivs_Result
   is
      C   : F.Check_Result := F.Check_Nonanalytic (Terms);
      Sum : F.Derivs := F.Zero;
   begin
      if not C.Ok then
         return Fail (C);
      end if;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return Fail (C);
      end if;
      if Terms /= null then
         for T of Terms.all loop
            declare
               One : constant F.Derivs_Result :=
                 Nonanalytic_One (T, Dens, Tau);
            begin
               if not One.Ok then
                  return One;
               end if;
               Sum := F.Plus (Sum, One.Value);
            end;
         end loop;
      end if;
      return F.Finite (Sum);
   end Nonanalytic_Terms;

   function Alphar
     (Res : F.Residual_Part; Dens, Tau : Real) return F.Derivs_Result
   is
      C : F.Check_Result := F.Check_Residual (Res);
   begin
      if not C.Ok then
         return Fail (C);
      end if;
      C := Check_Point (Dens, Tau);
      if not C.Ok then
         return Fail (C);
      end if;
      declare
         P : constant F.Derivs_Result := Power_Terms (Res.Power, Dens, Tau);
      begin
         if not P.Ok then
            return P;
         end if;
         declare
            G : constant F.Derivs_Result := Gauss_Terms (Res.Gauss, Dens, Tau);
         begin
            if not G.Ok then
               return G;
            end if;
            declare
               N : constant F.Derivs_Result :=
                 Nonanalytic_Terms (Res.Nonanalytic, Dens, Tau);
            begin
               if not N.Ok then
                  return N;
               end if;
               return F.Finite (F.Plus (F.Plus (P.Value, G.Value), N.Value));
            end;
         end;
      end;
   end Alphar;

end Ricemath_Helmholtz.Residual;
