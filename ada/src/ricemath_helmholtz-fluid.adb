with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Fluid is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Max_Exponent : constant := 64;

   Done : constant Check_Result := (Ok => True);

   function Bad (Name, Reason : String) return Check_Result
   is (Ok => False, Failure => Invalid_Input_Error (Name, Reason));

   function Plus (X, Y : Derivs) return Derivs
   is (A    => X.A + Y.A,
       A_D  => X.A_D + Y.A_D,
       A_T  => X.A_T + Y.A_T,
       A_DD => X.A_DD + Y.A_DD,
       A_DT => X.A_DT + Y.A_DT,
       A_TT => X.A_TT + Y.A_TT);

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

   function Check_Positive (Name : String; V : Real) return Check_Result
   is (if Ops.Is_Finite (V) and then V > 0.0
       then Done
       else Bad (Name, "must be finite and greater than 0"));

   function Check_Finite (Name : String; V : Real) return Check_Result
   is (if Ops.Is_Finite (V) then Done else Bad (Name, "must be finite"));

   function Check_Non_Negative (Name : String; V : Real) return Check_Result
   is (if Ops.Is_Finite (V) and then V >= 0.0
       then Done
       else Bad (Name, "must be finite and at least 0"));

   function Check_Rule
     (Name : String; Holds : Boolean; Reason : String) return Check_Result
   is (if Holds then Done else Bad (Name, Reason));

   function Check_D (D : Natural) return Check_Result
   is (Check_Rule ("d", D in 1 .. Max_Exponent, "must be in 1..=64"));

   function Check_Power (Terms : Power_Access) return Check_Result is
   begin
      if Terms = null then
         return Done;
      end if;
      for T of Terms.all loop
         declare
            Steps : constant array (1 .. 5) of Check_Result :=
              [Check_Finite ("n", T.N),
               Check_D (T.D),
               Check_Finite ("t", T.T),
               Check_Rule ("l", T.L <= Max_Exponent, "must be at most 64"),
               (if T.L > 0 then Check_Positive ("gamma", T.Gamma)
                else Done)];
         begin
            for S of Steps loop
               if not S.Ok then
                  return S;
               end if;
            end loop;
         end;
      end loop;
      return Done;
   end Check_Power;

   function Check_Gauss (Terms : Gauss_Access) return Check_Result is
   begin
      if Terms = null then
         return Done;
      end if;
      for T of Terms.all loop
         declare
            Steps : constant array (1 .. 7) of Check_Result :=
              [Check_Finite ("n", T.N),
               Check_D (T.D),
               Check_Finite ("t", T.T),
               Check_Non_Negative ("eta", T.Eta),
               Check_Non_Negative ("beta", T.Beta),
               Check_Finite ("gamma", T.Gamma),
               Check_Finite ("epsilon", T.Epsilon)];
         begin
            for S of Steps loop
               if not S.Ok then
                  return S;
               end if;
            end loop;
         end;
      end loop;
      return Done;
   end Check_Gauss;

   function Check_Nonanalytic
     (Terms : Nonanalytic_Access) return Check_Result is
   begin
      if Terms = null then
         return Done;
      end if;
      for T of Terms.all loop
         declare
            Steps : constant array (1 .. 8) of Check_Result :=
              [Check_Finite ("n", T.N),
               Check_Rule
                 ("a",
                  Ops.Is_Finite (T.A) and then T.A >= 1.0,
                  "must be finite and at least 1"),
               Check_Positive ("b", T.B),
               Check_Rule
                 ("beta",
                  T.Beta > 0.0 and then T.Beta <= 0.5,
                  "must be greater than 0 and at most 1/2"),
               Check_Positive ("big_a", T.Big_A),
               Check_Positive ("big_b", T.Big_B),
               Check_Positive ("big_c", T.Big_C),
               Check_Positive ("big_d", T.Big_D)];
         begin
            for S of Steps loop
               if not S.Ok then
                  return S;
               end if;
            end loop;
         end;
      end loop;
      return Done;
   end Check_Nonanalytic;

   function Check_Residual (R : Residual_Part) return Check_Result is
      P : constant Check_Result := Check_Power (R.Power);
      G : constant Check_Result := Check_Gauss (R.Gauss);
   begin
      if not P.Ok then
         return P;
      elsif not G.Ok then
         return G;
      end if;
      return Check_Nonanalytic (R.Nonanalytic);
   end Check_Residual;

end Ricemath_Helmholtz.Fluid;
