with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Ideal is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   C64_Ln2 : constant Long_Float := 0.693_147_180_559_945_309_4;
   Ln2     : constant Real := Real (C64_Ln2);

   Positive_Text : constant String := "must be finite and greater than 0";

   function Fail (Name, Reason : String) return Derivs_Result
   is (Ok => False, Failure => Invalid_Input_Error (Name, Reason));

   function Bad_Positive (V : Real) return Boolean
   is (not (Ops.Is_Finite (V) and then V > 0.0));

   function Finite (D : Derivs) return Derivs_Result
   is (if Ops.Is_Finite (D.A)
         and then Ops.Is_Finite (D.A_D)
         and then Ops.Is_Finite (D.A_T)
         and then Ops.Is_Finite (D.A_DD)
         and then Ops.Is_Finite (D.A_DT)
         and then Ops.Is_Finite (D.A_TT)
       then (Ok => True, Value => D)
       else
         (Ok      => False,
          Failure =>
            No_Value_Error
              ("a derivative is not a finite value of the type")));

   function Alpha0
     (A1, A2, C : Real;
      Power     : Power_Array;
      Planck    : Planck_Array;
      Dens      : Real;
      Tau       : Real) return Derivs_Result
   is
      Tau2          : Real;
      D             : Derivs;
      P, X, Q, M, L : Real;
   begin
      if not Ops.Is_Finite (A1) then
         return Fail ("a1", "must be finite");
      elsif not Ops.Is_Finite (A2) then
         return Fail ("a2", "must be finite");
      elsif not Ops.Is_Finite (C) then
         return Fail ("c", "must be finite");
      end if;
      for Item of Power loop
         if not Ops.Is_Finite (Item.N) then
            return Fail ("n", "must be finite");
         elsif not Ops.Is_Finite (Item.T) then
            return Fail ("t", "must be finite");
         end if;
      end loop;
      for Item of Planck loop
         if not Ops.Is_Finite (Item.V) then
            return Fail ("v", "must be finite");
         elsif Bad_Positive (Item.Theta) then
            return Fail ("theta", Positive_Text);
         end if;
      end loop;
      if Bad_Positive (Dens) then
         return Fail ("delta", Positive_Text);
      elsif Bad_Positive (Tau) then
         return Fail ("tau", Positive_Text);
      end if;
      Tau2 := Tau * Tau;
      D.A := Ops.Ln (Dens) + A1 + A2 * Tau + C * Ops.Ln (Tau);
      D.A_T := A2 + C / Tau;
      D.A_TT := -(C / Tau2);
      for Item of Power loop
         P := Item.N * Ops.Pow_F (Tau, Item.T);
         D.A := D.A + P;
         D.A_T := D.A_T + Item.T * P / Tau;
         D.A_TT := D.A_TT + Item.T * (Item.T - 1.0) * P / Tau2;
      end loop;
      for Item of Planck loop
         X := Item.Theta * Tau;
         Q := Ops.Exp (-X);
         M := Ops.Exp_M1 (-X);
         L := (if X <= Ln2 then Ops.Ln (-M) else Ops.Ln_1P (-Q));
         D.A := D.A + Item.V * L;
         D.A_T := D.A_T + Item.V * Item.Theta * (Q / (-M));
         D.A_TT := D.A_TT - Item.V * Item.Theta * Item.Theta * (Q / (M * M));
      end loop;
      D.A_D := 1.0 / Dens;
      D.A_DD := -(1.0 / (Dens * Dens));
      D.A_DT := 0.0;
      return Finite (D);
   end Alpha0;

   function Sinh_Cosh_Terms
     (Sinh, Cosh : Planck_Array; Tau : Real) return Derivs_Result
   is
      Four                 : constant Real := 4.0;
      D                    : Derivs;
      X, Twice, Q, M, P, L : Real;

      procedure Add (Item : Planck_Term; Is_Sinh : Boolean);

      procedure Add (Item : Planck_Term; Is_Sinh : Boolean) is
      begin
         X := Item.Theta * Tau;
         Twice := 2.0 * X;
         Q := Ops.Exp (-Twice);
         M := Ops.Exp_M1 (-Twice);
         P := 1.0 + Q;
         if Is_Sinh then
            L := (if Twice <= Ln2 then Ops.Ln (-M) else Ops.Ln_1P (-Q));
            D.A := D.A + Item.V * (X + L - Ln2);
            D.A_T := D.A_T + Item.V * Item.Theta * (P / (-M));
            D.A_TT :=
              D.A_TT - Item.V * Item.Theta * Item.Theta * (Four * Q / (M * M));
         else
            D.A := D.A - Item.V * (X + Ops.Ln_1P (Q) - Ln2);
            D.A_T := D.A_T - Item.V * Item.Theta * (-M / P);
            D.A_TT :=
              D.A_TT - Item.V * Item.Theta * Item.Theta * (Four * Q / (P * P));
         end if;
      end Add;
   begin
      for Item of Sinh loop
         if not Ops.Is_Finite (Item.V) then
            return Fail ("v", "must be finite");
         elsif Bad_Positive (Item.Theta) then
            return Fail ("theta", Positive_Text);
         end if;
      end loop;
      for Item of Cosh loop
         if not Ops.Is_Finite (Item.V) then
            return Fail ("v", "must be finite");
         elsif Bad_Positive (Item.Theta) then
            return Fail ("theta", Positive_Text);
         end if;
      end loop;
      if Bad_Positive (Tau) then
         return Fail ("tau", Positive_Text);
      end if;
      for Item of Sinh loop
         Add (Item, True);
      end loop;
      for Item of Cosh loop
         Add (Item, False);
      end loop;
      return Finite (D);
   end Sinh_Cosh_Terms;

end Ricemath_Helmholtz.Ideal;
