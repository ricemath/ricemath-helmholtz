with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Helmholtz.Float_Ops;

package body Ricemath_Helmholtz.Water_Transport is

   package Ops is new Ricemath_Helmholtz.Float_Ops (Real);
   package Ops64 is new Ricemath_Helmholtz.Float_Ops (Long_Float);
   package LEF renames Ada.Numerics.Long_Elementary_Functions;

   --  IAPWS R12-08, table 2: sparse coefficients (I, J, H).
   type Visc_Term is record
      I, J : Natural;
      H    : Long_Float;
   end record;

   Visc_Terms : constant array (1 .. 21) of Visc_Term :=
     [(0, 0, 0.520_094),
      (1, 0, 0.085_089_5),
      (2, 0, -1.08374),
      (3, 0, -0.289_555),
      (0, 1, 0.222_531),
      (1, 1, 0.999_115),
      (2, 1, 1.88797),
      (3, 1, 1.26613),
      (5, 1, 0.120_573),
      (0, 2, -0.281_378),
      (1, 2, -0.906_851),
      (2, 2, -0.772_479),
      (3, 2, -0.489_837),
      (4, 2, -0.257_040),
      (0, 3, 0.161_913),
      (1, 3, 0.257_399),
      (0, 4, -0.032_537_2),
      (3, 4, 0.069_845_2),
      (4, 5, 0.008_721_02),
      (3, 6, -0.004_356_73),
      (5, 6, -0.000_593_264)];

   --  IAPWS R15-11, table 2: rows are powers of (1/Tr - 1), columns
   --  powers of (rho/322 - 1).
   Cond_Table : constant array (0 .. 4, 0 .. 5) of Long_Float :=
     [[1.603_973_57,
       -0.646_013_523,
       0.111_443_906,
       0.102_997_357,
       -0.050_412_363_4,
       0.006_098_592_58],
      [2.337_718_42,
       -2.788_437_78,
       1.536_161_67,
       -0.463_045_512,
       0.083_282_701_9,
       -0.007_192_012_45],
      [2.196_505_29,
       -4.545_807_85,
       3.557_772_44,
       -1.409_449_78,
       0.275_418_278,
       -0.020_593_881_6],
      [-1.210_513_78, 1.608_129_89, -0.621_178_141, 0.071_637_322_4, 0.0, 0.0],
      [-2.720_337_0,
       4.575_863_31,
       -3.183_692_45,
       1.116_834_8,
       -0.192_683_05,
       0.012_913_842]];

   function Bad (Name, Reason : String) return Res.Result
   is (Res.Failed (Invalid_Input_Error (Name, Reason)));

   function Positive_Ok (V : Real) return Boolean
   is (Ops.Is_Finite (V) and then V > 0.0);

   function Non_Negative_Ok (V : Real) return Boolean
   is (Ops.Is_Finite (V) and then V >= 0.0);

   Not_Positive : constant String := "must be finite and greater than 0";
   Not_Non_Neg  : constant String := "must be finite and at least 0";

   function Transport (V : Real) return Res.Result
   is (if Ops.Is_Finite (V) and then V > 0.0
       then Res.Success (V)
       else
         Res.Failed
           (No_Value_Error ("nonpositive or nonfinite transport property")));

   --  The first bad field of (T, Rho), or a success marker.
   function Check_T_Rho (T, Rho : Real) return Res.Result
   is (if not Positive_Ok (T)
       then Bad ("t", Not_Positive)
       elsif not Non_Negative_Ok (Rho)
       then Bad ("rho", Not_Non_Neg)
       else Res.Success (0.0));

   --  Correlation length in Long_Float (nm). Ok is False for No_Value.
   procedure Correlation_Length
     (T, Rho, Derivative, Reference : Real;
      Xi                            : out Long_Float;
      Failure                       : out Error;
      Ok                            : out Boolean);

   function Viscosity_Y (Xi : Long_Float) return Long_Float;

   procedure Correlation_Length
     (T, Rho, Derivative, Reference : Real;
      Xi                            : out Long_Float;
      Failure                       : out Error;
      Ok                            : out Boolean)
   is
      Chi : constant Long_Float :=
        Long_Float (Rho)
        / 322.0
        * (22.064E6 / 322.0)
        * (Long_Float (Derivative)
           - Long_Float (Reference) * 970.644 / Long_Float (T));
   begin
      Xi := 0.0;
      Failure := No_Value_Error ("nonfinite susceptibility difference");
      Ok := False;
      if not Ops64.Is_Finite (Chi) then
         return;
      end if;
      if Chi > 0.0 then
         Xi := 0.13 * Ops64.Pow_F (Chi / 0.06, 0.630 / 1.239);
      end if;
      if Ops64.Is_Finite (Xi) then
         Ok := True;
      else
         Failure := No_Value_Error ("nonfinite correlation length");
      end if;
   end Correlation_Length;

   function Viscosity_Y (Xi : Long_Float) return Long_Float is
      A : constant Long_Float := Xi / 1.9;
      B : constant Long_Float := Xi / 1.1;
   begin
      if Xi <= 0.381_701_641_6 then
         return
           A
           * Ops64.Pow_F (B, 5.0)
           / 5.0
           * (1.0 - A + A * A - 765.0 / 504.0 * B * B);
      end if;
      declare
         Root : constant Long_Float := LEF.Sqrt (1.0 + B * B);
         Psi  : constant Long_Float := LEF.Arctan (B);
         S    : constant Long_Float := B / Root;
         Cos  : constant Long_Float := 1.0 / Root;
         W    : constant Long_Float :=
           LEF.Sqrt (abs ((A - 1.0) / (A + 1.0))) * B / (Root + 1.0);
         L    : constant Long_Float :=
           (if A > 1.0
            then Ops64.Ln_1P (W) - Ops64.Ln_1P (-W)
            else 2.0 * LEF.Arctan (W));
      begin
         return
           (3.0 * S - 4.0 * S * S * S)
           / 12.0
           - (2.0 * S * Cos) / (4.0 * A)
           + (1.0 - 1.25 * A * A) * S / (A * A)
           - ((1.0 - 1.5 * A * A)
              * Psi
              - Ops64.Pow_F (abs (A * A - 1.0), 1.5) * L)
             / (A * A * A);
      end;
   end Viscosity_Y;

   function Water_Viscosity (T, Rho : Real) return Res.Result is
      Check : constant Res.Result := Check_T_Rho (T, Rho);
      Tr    : Real;
      R     : Real;
      Inv   : Real;
      Gas   : Real;
      Sum   : Real := 0.0;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Tr := T / 647.096;
      R := Rho / 322.0;
      Inv := 1.0 / Tr;
      Gas := 1.67752 + Inv * (2.20462 + Inv * (0.636_656_4 - Inv * 0.241_605));
      for Term of Visc_Terms loop
         Sum :=
           Sum
           + Real (Term.H)
             * Ops.Powi (Inv - 1.0, Term.I)
             * Ops.Powi (R - 1.0, Term.J);
      end loop;
      return Transport (1.0E-4 * Ops.Sqrt (Tr) / Gas * Ops.Exp (R * Sum));
   end Water_Viscosity;

   function Water_Viscosity_Enhanced
     (T, Rho, Drho_Dp, Drho_Dp_Ref : Real) return Res.Result
   is
      Check   : constant Res.Result := Check_T_Rho (T, Rho);
      Xi      : Long_Float;
      Failure : Error;
      Ok      : Boolean;
      Base    : Res.Result;
   begin
      if not Check.Ok then
         return Check;
      elsif not Non_Negative_Ok (Drho_Dp) then
         return Bad ("drho_dp", Not_Non_Neg);
      elsif not Non_Negative_Ok (Drho_Dp_Ref) then
         return Bad ("drho_dp_ref", Not_Non_Neg);
      end if;
      Correlation_Length (T, Rho, Drho_Dp, Drho_Dp_Ref, Xi, Failure, Ok);
      if not Ok then
         return Res.Failed (Failure);
      end if;
      Base := Water_Viscosity (T, Rho);
      if not Base.Ok then
         return Base;
      end if;
      return
        Transport (Base.Value * Real (Ops64.Exp (0.068 * Viscosity_Y (Xi))));
   end Water_Viscosity_Enhanced;

   function Water_Conductivity (T, Rho : Real) return Res.Result is
      Check : constant Res.Result := Check_T_Rho (T, Rho);
      Tr    : Real;
      R     : Real;
      Inv   : Real;
      Gas   : Real;
      Sum   : Real := 0.0;
      Poly  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Tr := T / 647.096;
      R := Rho / 322.0;
      Inv := 1.0 / Tr;
      Gas :=
        0.002_443_221
        + Inv
          * (0.013_230_95
             + Inv
               * (0.006_770_357
                  + Inv * (-0.003_454_586 + Inv * 0.000_409_626_6)));
      for Row in reverse 0 .. 4 loop
         Poly := 0.0;
         for Col in reverse 0 .. 5 loop
            Poly := Poly * (R - 1.0) + Real (Cond_Table (Row, Col));
         end loop;
         Sum := Sum * (Inv - 1.0) + Poly;
      end loop;
      return Transport (0.001 * Ops.Sqrt (Tr) / Gas * Ops.Exp (R * Sum));
   end Water_Conductivity;

   function Water_Conductivity_Enhanced
     (T, Rho : Real; Critical : Conductivity_Critical) return Res.Result
   is
      Check   : constant Res.Result := Check_T_Rho (T, Rho);
      Xi      : Long_Float;
      Failure : Error;
      Ok      : Boolean;
      Base    : Res.Result;
      Pi      : constant Long_Float := 3.141_592_653_589_793_238_46;
   begin
      if not Check.Ok then
         return Check;
      elsif not Positive_Ok (Critical.Cp) then
         return Bad ("cp", Not_Positive);
      elsif not Positive_Ok (Critical.Cv) then
         return Bad ("cv", Not_Positive);
      elsif not (Critical.Cv <= Critical.Cp) then
         return Bad ("cv", "must not exceed cp");
      elsif not Positive_Ok (Critical.Viscosity) then
         return Bad ("viscosity", Not_Positive);
      elsif not Non_Negative_Ok (Critical.Drho_Dp) then
         return Bad ("drho_dp", Not_Non_Neg);
      elsif not Non_Negative_Ok (Critical.Drho_Dp_Ref) then
         return Bad ("drho_dp_ref", Not_Non_Neg);
      end if;
      Correlation_Length
        (T, Rho, Critical.Drho_Dp, Critical.Drho_Dp_Ref, Xi, Failure, Ok);
      if not Ok then
         return Res.Failed (Failure);
      end if;
      Base := Water_Conductivity (T, Rho);
      if not Base.Ok then
         return Base;
      end if;
      declare
         Y : constant Long_Float := Xi / 0.40;
      begin
         --  R15-11 (21): no enhancement for tiny y, and none at rho = 0.
         if Y < 1.2E-7 or else Rho = 0.0 then
            return Base;
         end if;
         declare
            R     : constant Long_Float := Long_Float (Rho) / 322.0;
            Cp    : constant Long_Float := Long_Float (Critical.Cp);
            Ratio : constant Long_Float := Long_Float (Critical.Cv) / Cp;
            Z     : constant Long_Float :=
              2.0
              / (Pi * Y)
              * ((1.0 - Ratio)
                 * LEF.Arctan (Y)
                 + Ratio * Y
                 + Ops64.Exp_M1 (-1.0 / (1.0 / Y + Y * Y / (3.0 * R * R))));
            Enh   : constant Long_Float :=
              0.001
              * 177.8514
              * R
              * (Cp / 461.51805)
              * (Long_Float (T) / 647.096)
              / (Long_Float (Critical.Viscosity) / 1.0E-6)
              * Z;
         begin
            return Transport (Base.Value + Real (Enh));
         end;
      end;
   end Water_Conductivity_Enhanced;

end Ricemath_Helmholtz.Water_Transport;
