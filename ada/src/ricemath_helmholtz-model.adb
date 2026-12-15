package body Ricemath_Helmholtz.Model is

   function Check_Ideal (M : Fluid_Model) return F.Check_Result;

   function Check_Ideal (M : Fluid_Model) return F.Check_Result is
      Last : F.Check_Result := F.Check_Finite ("a1", M.A1);
   begin
      if Last.Ok then
         Last := F.Check_Finite ("a2", M.A2);
      end if;
      if Last.Ok then
         Last := F.Check_Finite ("c", M.C);
      end if;
      if Last.Ok and then M.Ideal_Power /= null then
         for T of M.Ideal_Power.all loop
            Last := F.Check_Finite ("n", T.N);
            if Last.Ok then
               Last := F.Check_Finite ("t", T.T);
            end if;
            exit when not Last.Ok;
         end loop;
      end if;
      if Last.Ok and then M.Ideal_Planck /= null then
         for T of M.Ideal_Planck.all loop
            Last := F.Check_Finite ("v", T.V);
            if Last.Ok then
               Last := F.Check_Positive ("theta", T.Theta);
            end if;
            exit when not Last.Ok;
         end loop;
      end if;
      return Last;
   end Check_Ideal;

   function Check (M : Fluid_Model) return F.Check_Result is
      Steps : constant array (1 .. 8) of F.Check_Result :=
        [F.Check_Positive ("t_red", M.T_Red),
         F.Check_Positive ("rho_red", M.Rho_Red),
         F.Check_Positive ("r", M.R),
         F.Check_Positive ("molar_mass", M.Molar_Mass),
         F.Check_Positive ("t_crit", M.T_Crit),
         F.Check_Positive ("p_crit", M.P_Crit),
         F.Check_Positive ("rho_crit", M.Rho_Crit),
         F.Check_Positive ("rho_max", M.Rho_Max)];
      Last  : F.Check_Result;
   begin
      for S of Steps loop
         if not S.Ok then
            return S;
         end if;
      end loop;
      Last :=
        F.Check_Rule
          ("rho_max", M.Rho_Max > M.Rho_Crit, "must be greater than rho_crit");
      if Last.Ok then
         Last := Check_Ideal (M);
      end if;
      if Last.Ok then
         Last := F.Check_Residual (M.Residual);
      end if;
      return Last;
   end Check;

end Ricemath_Helmholtz.Model;
