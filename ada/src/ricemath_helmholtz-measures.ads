--  Measured numbers of the Ada binding: a value with a standard deviation,
--  and the result record of an uncertain call (value, standard deviation,
--  gradient and a note). The rule is the Rust module uncertain: the value
--  has the bits of the plain call.

generic
   type Real is digits <>;
package Ricemath_Helmholtz.Measures with
    SPARK_Mode => Off
    --  Off: float arithmetic is not proved.
is

   --  A value with a standard deviation (zero for an exact value).
   type Measured is record
      Value   : Real;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (V : Real) return Measured
   is (Value => V, Std_Dev => 0.0);

   --  The note of an output.
   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Text;
      --  The input name for Near_Limit, the reason for Unavailable.
   end record;

   --  "" for no note, "near_limit: t" or "unavailable: reason".
   function Image (N : Note) return String;

   --  The binding exception: the value of an unavailable output is read.
   Unavailable_Output : exception;

   type Uncertain (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value    : Real := 0.0;
            Std_Dev  : Real := 0.0;
            Gradient : Real := 0.0;
            Info     : Note;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The value; raises Unavailable_Output when the note says so.
   function Value_Of (U : Uncertain) return Real
   with Pre => U.Ok;

   --  True when the std dev is finite and at least 0.
   function Valid_Std_Dev (U : Real) return Boolean
   is (U >= 0.0 and then U <= Real'Last);

   --  sqrt (g * g * u * u * 1) for one input: |g| u.
   function Propagate_One (G, U : Real) return Real;

end Ricemath_Helmholtz.Measures;
