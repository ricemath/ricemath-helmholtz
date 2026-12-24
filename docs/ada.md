# Ada

The Ada package `Ricemath_Helmholtz` is a generic library. You choose the float type when you
instantiate a package. The ancillary package gives the boiling-line pressure, the saturated
densities and the surface tension of a fluid that you describe with your own coefficients.

## Plain usage

```ada
with Ricemath_Helmholtz.Ancillary;

procedure Plain is
   package A is new Ricemath_Helmholtz.Ancillary (Long_Float);
   Terms : constant A.Term_Array := [(N => -4.0, T => 1.5)];
   P : constant A.Res.Result := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
begin
   if P.Ok then
      null;  --  P.Value is the pressure in Pa.
   end if;
end Plain;
```

A call gives a `Result`: a value, or an error as a value. You write the literals as they are, with
no qualified expression. The coefficients here are made up; they are not a real fluid.

## Optional uncertainty

When a temperature has a standard deviation, give it as a `Measured` value. The same function
name then gives the value, the standard deviation, the gradient and a note. Both calls side by side:

```ada
M : constant A.Meas.Measured := (Value => 200.0, Std_Dev => 0.5);

P : constant A.Res.Result  := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0);
U : constant A.Meas.Uncertain := A.Ancillary_Pressure (Terms, 250.0, 2.0e6, M);
```

`U.Value` has the same bits as `P.Value`. `U.Std_Dev` is the standard deviation and `U.Gradient`
is the slope with respect to the temperature. An exact input has `Std_Dev => 0.0` (or use
`A.Meas.Exact`).

Note access: `A.Meas.Image (U.Info)` gives the text of the note. It is empty for no note and
`near_limit: t` when the temperature plus or minus 2 standard deviations leaves its range. The
call still gives the full result. `A.Meas.Value_Of (U)` raises `Unavailable_Output` when a note
says that the output is unavailable. A standard deviation that is negative, infinite or NaN gives
an error that names `std_dev`; other errors keep their plain reason.

Plain calls do not change: their types, errors, result bits, dependencies and speed stay the same.
