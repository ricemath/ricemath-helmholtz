with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Virial is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   use type M.Ideal_Power_Access;
   use type M.Ideal_Planck_Access;

   No_Power  : constant I.Power_Array (1 .. 0) := [];
   No_Planck : constant I.Planck_Array (1 .. 0) := [];

   function Finite_Value (V : Real) return Res.Result is
   begin
      if Ops.Is_Finite (V) then
         return Res.Success (V);
      end if;
      return
        Res.Failed
          (No_Value_Error ("the result is not a finite value of the type"));
   end Finite_Value;

   --  The fluid check, then t.
   function Check_Input
     (Fluid : M.Fluid_Model; T : Real) return F.Check_Result;

   function Check_Input
     (Fluid : M.Fluid_Model; T : Real) return F.Check_Result
   is
      C : constant F.Check_Result := M.Check (Fluid);
   begin
      if not C.Ok then
         return C;
      end if;
      return F.Check_Positive ("t", T);
   end Check_Input;

   --  The fluid check, then t_lo, then t_hi.
   function Check_Interval
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return F.Check_Result;

   function Check_Interval
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return F.Check_Result
   is
      C : constant F.Check_Result := M.Check (Fluid);
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         L : constant F.Check_Result := F.Check_Positive ("t_lo", T_Lo);
      begin
         if not L.Ok then
            return L;
         end if;
      end;
      return
        F.Check_Rule
          ("t_hi",
           Ops.Is_Finite (T_Hi) and then T_Hi > T_Lo,
           "must be finite and greater than t_lo");
   end Check_Interval;

   function Virial_B (Fluid : M.Fluid_Model; T : Real) return Res.Result is
      C : constant F.Check_Result := Check_Input (Fluid, T);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      declare
         Re : constant F.Derivs_Result :=
           R.Alphar (Fluid.Residual, 0.0, Fluid.T_Red / T);
      begin
         if not Re.Ok then
            return Res.Failed (Re.Failure);
         end if;
         return Finite_Value (Re.Value.A_D / Fluid.Rho_Red);
      end;
   end Virial_B;

   function Virial_C (Fluid : M.Fluid_Model; T : Real) return Res.Result is
      C : constant F.Check_Result := Check_Input (Fluid, T);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      declare
         Re  : constant F.Derivs_Result :=
           R.Alphar (Fluid.Residual, 0.0, Fluid.T_Red / T);
         Rho : constant Real := Fluid.Rho_Red;
      begin
         if not Re.Ok then
            return Res.Failed (Re.Failure);
         end if;
         return Finite_Value (Re.Value.A_DD / (Rho * Rho));
      end;
   end Virial_C;

   function Virial_B_Dt (Fluid : M.Fluid_Model; T : Real) return Res.Result is
      C : constant F.Check_Result := Check_Input (Fluid, T);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      declare
         Tau : constant Real := Fluid.T_Red / T;
         Re  : constant F.Derivs_Result :=
           R.Alphar (Fluid.Residual, 0.0, Tau);
      begin
         if not Re.Ok then
            return Res.Failed (Re.Failure);
         end if;
         return Finite_Value (-(Tau / T) * Re.Value.A_DT / Fluid.Rho_Red);
      end;
   end Virial_B_Dt;

   --  The function whose sign changes: B, or t dB/dT - B when Inversion.
   function Value_At
     (Fluid : M.Fluid_Model; T : Real; Inversion : Boolean)
      return Res.Result;

   function Value_At
     (Fluid : M.Fluid_Model; T : Real; Inversion : Boolean) return Res.Result
   is
   begin
      if not Inversion then
         return Virial_B (Fluid, T);
      end if;
      declare
         Dt : constant Res.Result := Virial_B_Dt (Fluid, T);
      begin
         if not Dt.Ok then
            return Dt;
         end if;
         declare
            B : constant Res.Result := Virial_B (Fluid, T);
         begin
            if not B.Ok then
               return B;
            end if;
            return Finite_Value (T * Dt.Value - B.Value);
         end;
      end;
   end Value_At;

   --  The bisection of both interval functions, step for step as in Rust.
   function Bisect
     (Fluid     : M.Fluid_Model;
      T_Lo      : Real;
      T_Hi      : Real;
      Inversion : Boolean;
      Reason    : String) return Res.Result;

   function Bisect
     (Fluid     : M.Fluid_Model;
      T_Lo      : Real;
      T_Hi      : Real;
      Inversion : Boolean;
      Reason    : String) return Res.Result
   is
      Lo  : Real := T_Lo;
      Hi  : Real := T_Hi;
      Fl  : Res.Result := Value_At (Fluid, Lo, Inversion);
      Fh  : constant Res.Result := Value_At (Fluid, Hi, Inversion);
      Mid : Real := Lo;
   begin
      if not Fl.Ok then
         return Fl;
      elsif not Fh.Ok then
         return Fh;
      elsif abs Fl.Value <= 0.0 then
         return Res.Success (Lo);
      elsif abs Fh.Value <= 0.0 then
         return Res.Success (Hi);
      elsif (Fl.Value > 0.0) = (Fh.Value > 0.0) then
         return Res.Failed (No_Value_Error (Reason));
      end if;
      for Step in 1 .. 200 loop
         Mid := Lo + 0.5 * (Hi - Lo);
         if Mid <= Lo or else Mid >= Hi then
            return Res.Success (Mid);
         end if;
         declare
            Fm : constant Res.Result := Value_At (Fluid, Mid, Inversion);
         begin
            if not Fm.Ok then
               return Fm;
            elsif abs Fm.Value <= 0.0 then
               return Res.Success (Mid);
            elsif (Fm.Value > 0.0) = (Fl.Value > 0.0) then
               Lo := Mid;
               Fl := Fm;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Res.Success (Mid);
   end Bisect;

   function Boyle_Temperature
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result
   is
      C : constant F.Check_Result := Check_Interval (Fluid, T_Lo, T_Hi);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      return
        Bisect
          (Fluid, T_Lo, T_Hi, False, "B does not change sign on the interval");
   end Boyle_Temperature;

   function Joule_Thomson_Zero_Density
     (Fluid : M.Fluid_Model; T : Real) return Res.Result
   is
      C : constant F.Check_Result := Check_Input (Fluid, T);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      declare
         Tau : constant Real := Fluid.T_Red / T;
         B   : constant Res.Result := Virial_B (Fluid, T);
         Db  : constant Res.Result := Virial_B_Dt (Fluid, T);
      begin
         if not B.Ok then
            return B;
         elsif not Db.Ok then
            return Db;
         end if;
         declare
            Id : constant I.Derivs_Result :=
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
                 1.0,
                 Tau);
         begin
            if not Id.Ok then
               return Res.Failed (Id.Failure);
            end if;
            declare
               Cp0 : constant Real :=
                 Fluid.R * (1.0 - Tau * Tau * Id.Value.A_TT);
            begin
               return Finite_Value ((T * Db.Value - B.Value) / Cp0);
            end;
         end;
      end;
   end Joule_Thomson_Zero_Density;

   function Joule_Thomson_Inversion_Zero_Density
     (Fluid : M.Fluid_Model; T_Lo, T_Hi : Real) return Res.Result
   is
      C : constant F.Check_Result := Check_Interval (Fluid, T_Lo, T_Hi);
   begin
      if not C.Ok then
         return Res.Failed (C.Failure);
      end if;
      return
        Bisect
          (Fluid,
           T_Lo,
           T_Hi,
           True,
           "zero-density Joule-Thomson numerator does not change sign on"
           & " interval");
   end Joule_Thomson_Inversion_Zero_Density;

end Ricemath_Helmholtz.Virial;
