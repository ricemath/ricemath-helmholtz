package body Ricemath_Helmholtz.Saturation_P_Auto is

   function Saturation_P_From_Ancillary
     (Fluid                   : M.Fluid_Model;
      Pressure, Liquid, Vapor : A.Term_Array;
      T_Min, P                : Real) return SP.Saturation
   is
      T0 : constant A.Res.Result :=
        A.Ancillary_Temperature
          (Pressure, Fluid.T_Crit, Fluid.P_Crit, T_Min, P);
   begin
      if not T0.Ok then
         return (Ok => False, Failure => T0.Failure);
      end if;
      declare
         Rl : constant A.Res.Result :=
           A.Ancillary_Liquid_Density
             (Liquid, Fluid.T_Crit, Fluid.Rho_Crit, T0.Value);
      begin
         if not Rl.Ok then
            return (Ok => False, Failure => Rl.Failure);
         end if;
         declare
            Rv : constant A.Res.Result :=
              A.Ancillary_Vapor_Density
                (Vapor, Fluid.T_Crit, Fluid.Rho_Crit, T0.Value);
         begin
            if not Rv.Ok then
               return (Ok => False, Failure => Rv.Failure);
            end if;
            return SP.Saturation_P (Fluid, P, T0.Value, Rl.Value, Rv.Value);
         end;
      end;
   end Saturation_P_From_Ancillary;

end Ricemath_Helmholtz.Saturation_P_Auto;
