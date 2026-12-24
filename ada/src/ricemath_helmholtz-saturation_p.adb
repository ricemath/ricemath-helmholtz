with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Saturation_P is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);

   Eps : constant Real := Real'Model_Epsilon;

   type Vec3 is array (1 .. 3) of Real;

   type Parts (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Pp, Pr, Pt, K, Kr, Kt : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Get_Parts (Fluid : M.Fluid_Model; T, Rho : Real) return Parts;

   function Get_Parts (Fluid : M.Fluid_Model; T, Rho : Real) return Parts is
      Dens : constant Real := Rho / Fluid.Rho_Red;
      Tau  : constant Real := Fluid.T_Red / T;
      Ar   : constant F.Derivs_Result := R.Alphar (Fluid.Residual, Dens, Tau);
   begin
      if not Ar.Ok then
         return (Ok => False, Failure => Ar.Failure);
      end if;
      declare
         D  : F.Derivs renames Ar.Value;
         RT : constant Real := Fluid.R * T;
         X1 : constant Real := Dens * D.A_D;
      begin
         return
           (Ok => True,
            Pp => Rho * RT * (1.0 + X1),
            Pr => RT * (1.0 + 2.0 * X1 + Dens * Dens * D.A_DD),
            Pt => Rho * Fluid.R * (1.0 + X1 - Dens * Tau * D.A_DT),
            K  => X1 + D.A + Ops.Ln (Dens),
            Kr => (2.0 * D.A_D + Dens * D.A_DD + 1.0 / Dens) / Fluid.Rho_Red,
            Kt => -(Tau / T) * (Dens * D.A_DT + D.A_T));
      end;
   end Get_Parts;

   function Det3 (A, B, C, D, E, G, H, J, K : Real) return Real
   is (A * (E * K - G * J) - B * (D * K - G * H) + C * (D * J - E * H));

   --  The Newton step by Cramer's rule.
   function Newton_Step (A, B : Parts; P : Real) return Vec3;

   function Newton_Step (A, B : Parts; P : Real) return Vec3 is
      U   : constant Real := -(A.Pp / P - 1.0);
      V   : constant Real := -(B.Pp / P - 1.0);
      W   : constant Real := -(A.K - B.K);
      M11 : constant Real := A.Pt / P;
      M12 : constant Real := A.Pr / P;
      M21 : constant Real := B.Pt / P;
      M23 : constant Real := B.Pr / P;
      M31 : constant Real := A.Kt - B.Kt;
      M32 : constant Real := A.Kr;
      M33 : constant Real := -B.Kr;
      Det : constant Real :=
        Det3 (M11, M12, 0.0, M21, 0.0, M23, M31, M32, M33);
   begin
      return
        [Det3 (U, M12, 0.0, V, 0.0, M23, W, M32, M33) / Det,
         Det3 (M11, U, 0.0, M21, V, M23, M31, W, M33) / Det,
         Det3 (M11, M12, U, M21, 0.0, V, M31, M32, W) / Det];
   end Newton_Step;

   type Halved (Ok : Boolean := False) is record
      case Ok is
         when True =>
            X : Vec3;
            E : Real;

         when False =>
            null;
      end case;
   end record;

   --  Halve the step until the point is inside the two-phase region.
   function Halve_Step (X, S : Vec3; Tc : Real) return Halved;

   function Halve_Step (X, S : Vec3; Tc : Real) return Halved is
      Lam : Real := 1.0;
   begin
      for Count in 1 .. 30 loop
         declare
            New_X : constant Vec3 :=
              [X (1) + Lam * S (1), X (2) + Lam * S (2), X (3) + Lam * S (3)];
         begin
            if New_X (1) > 0.0
              and then New_X (1) < Tc
              and then New_X (2) > New_X (3)
              and then New_X (3) > 0.0
              and then (for all V of New_X => Ops.Is_Finite (V))
            then
               declare
                  E : Real := 0.0;
               begin
                  for J in Vec3'Range loop
                     E := Real'Max (E, abs (Lam * S (J)) / New_X (J));
                  end loop;
                  return (Ok => True, X => New_X, E => E);
               end;
            end if;
            Lam := Lam / 2.0;
         end;
      end loop;
      return (Ok => False);
   end Halve_Step;

   function Saturation_P
     (Fluid : M.Fluid_Model; P, T0, Rho_L0, Rho_V0 : Real) return Saturation
   is
      Checks : constant array (1 .. 8) of F.Check_Result :=
        [M.Check (Fluid),
         F.Check_Positive ("p", P),
         F.Check_Rule ("p", P < Fluid.P_Crit, "must be below p_crit"),
         F.Check_Positive ("t0", T0),
         F.Check_Rule ("t0", T0 < Fluid.T_Crit, "must be below t_crit"),
         F.Check_Positive ("rho_l0", Rho_L0),
         F.Check_Positive ("rho_v0", Rho_V0),
         F.Check_Rule ("rho_v0", Rho_V0 < Rho_L0, "must be below rho_l0")];
      X      : Vec3 := [T0, Rho_L0, Rho_V0];
      Prev   : Real := Real'Last;
   begin
      for C of Checks loop
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
      end loop;
      for Count in 1 .. 100 loop
         declare
            A : constant Parts := Get_Parts (Fluid, X (1), X (2));
            B : constant Parts :=
              (if A.Ok then Get_Parts (Fluid, X (1), X (3)) else A);
         begin
            if not A.Ok then
               return (Ok => False, Failure => A.Failure);
            elsif not B.Ok then
               return (Ok => False, Failure => B.Failure);
            end if;
            declare
               H : constant Halved :=
                 Halve_Step (X, Newton_Step (A, B, P), Fluid.T_Crit);
            begin
               if not H.Ok then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Convergence_Error
                         ("saturation pressure step halving exhausted"));
               end if;
               X := H.X;
               if H.E <= 4.0 * Eps
                 or else (H.E <= 1024.0 * Eps and then H.E >= Prev)
               then
                  return
                    (Ok         => True,
                     T          => X (1),
                     Rho_L      => X (2),
                     Rho_V      => X (3),
                     Iterations => Count);
               end if;
               Prev := H.E;
            end;
         end;
      end loop;
      return
        (Ok      => False,
         Failure =>
           No_Convergence_Error ("saturation pressure iteration exhausted"));
   end Saturation_P;

end Ricemath_Helmholtz.Saturation_P;
