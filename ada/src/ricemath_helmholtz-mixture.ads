--  The mixture items of src/mixture.rs: the GERG-2008 and Lemmon-Jacobsen
--  reducing functions, the mixture Helmholtz energy, and the departure
--  function. The forms are from recall in the Rust crate (read: none), so
--  check them against the papers before you use published parameters. No
--  fluid coefficient is stored here: the caller gives all values.
--  The composition arrays have the length of X. A pair array has
--  n (n - 1) / 2 entries, in the order (1,2) (1,3) ... (2,3) ...

with Ricemath_Helmholtz.Fluid;
with Ricemath_Helmholtz.Ideal;
with Ricemath_Helmholtz.Residual;

generic
   type Real is digits <>;
   with package F is new Ricemath_Helmholtz.Fluid (Real);
   with package I is new Ricemath_Helmholtz.Ideal (Real);
   with package R is new Ricemath_Helmholtz.Residual (Real, F);
package Ricemath_Helmholtz.Mixture with
    SPARK_Mode => Off
    --  Off: float arithmetic and math functions are not proved.
is

   type Real_Array is array (Positive range <>) of Real;

   type Pure_Critical is record
      T_C, Rho_C : Real;
   end record;
   type Pure_Array is array (Positive range <>) of Pure_Critical;

   type Gerg_Pair is record
      Beta_T, Gamma_T, Beta_V, Gamma_V : Real;
   end record;
   type Gerg_Pair_Array is array (Positive range <>) of Gerg_Pair;

   type Lj_Pair is record
      Zeta_T, Zeta_V : Real;
   end record;
   type Lj_Pair_Array is array (Positive range <>) of Lj_Pair;

   type Reducing is record
      T_R, Rho_R : Real;
   end record;

   --  n delta^d tau^t exp (-eta (delta - epsilon)^2 - beta (delta - gamma)).
   type Gerg_Term is record
      N, T, Eta, Epsilon, Beta, Gamma : Real;
      D                               : Natural;
   end record;
   type Gerg_Array is array (Positive range <>) of Gerg_Term;
   type Gerg_Access is access constant Gerg_Array;

   type Ideal_Power_Access is access constant I.Power_Array;
   type Ideal_Planck_Access is access constant I.Planck_Array;

   --  A pure component: critical values, ideal part and residual part.
   --  A null access: no terms.
   type Component is record
      Critical     : Pure_Critical;
      A1, A2, C    : Real;
      Ideal_Power  : Ideal_Power_Access;
      Ideal_Planck : Ideal_Planck_Access;
      Residual     : F.Residual_Part;
   end record;
   type Component_Array is array (Positive range <>) of Component;

   --  F times the terms of one pair (null access: no terms).
   type Departure_Pair is record
      Factor : Real;
      Power  : F.Power_Access;
      Gerg   : Gerg_Access;
   end record;
   type Departure_Array is array (Positive range <>) of Departure_Pair;

   type Alpha is record
      Ideal, Residual : F.Derivs;
   end record;

   --  Status.Ok is True, or Status.Failure holds the first error. On an
   --  error the content of the output arrays and records is not defined.
   --  Dt_Dx and Drho_Dx have the length of X.

   procedure Reducing_Gerg
     (X       : Real_Array;
      Pure    : Pure_Array;
      Pairs   : Gerg_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result);

   procedure Reducing_Lj
     (X       : Real_Array;
      Pure    : Pure_Array;
      Pairs   : Lj_Pair_Array;
      Dt_Dx   : out Real_Array;
      Drho_Dx : out Real_Array;
      Value   : out Reducing;
      Status  : out F.Check_Result);

   --  The Helmholtz energy of the mixture without departure. Ideal_Dx and
   --  Residual_Dx are the composition derivatives of the value.
   procedure Mixture_Alpha
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Dens, Tau   : Real;
      Ideal_Dx    : out Real_Array;
      Residual_Dx : out Real_Array;
      Value       : out Alpha;
      Status      : out F.Check_Result);

   --  sum_{i<j} x_i x_j F_ij alphar_ij with its delta and tau derivatives.
   procedure Departure
     (X         : Real_Array;
      Pairs     : Departure_Array;
      Dens, Tau : Real;
      Dx        : out Real_Array;
      Value     : out F.Derivs;
      Status    : out F.Check_Result);

   --  Mixture_Alpha with the departure added to the residual part.
   procedure Mixture_Alpha_Departure
     (X           : Real_Array;
      Components  : Component_Array;
      Red         : Reducing;
      Pairs       : Departure_Array;
      Dens, Tau   : Real;
      Ideal_Dx    : out Real_Array;
      Residual_Dx : out Real_Array;
      Value       : out Alpha;
      Status      : out F.Check_Result);

end Ricemath_Helmholtz.Mixture;
