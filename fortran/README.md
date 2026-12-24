# Fortran

The Fortran module `ricemath_helmholtz` is a thin layer over the C library. Every function returns a
status: 0 is success, any other value is an error code. On an error the output argument is not changed.

## Plain usage

```fortran
program plain
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  type(rmh_ancillary_term) :: terms(1)
  real(c_double) :: p
  integer(c_int32_t) :: status
  terms(1) = rmh_ancillary_term(-4.0_c_double, 1.5_c_double)
  status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, 200.0_c_double, p)
  if (status == 0) print *, p   ! the pressure in Pa
end program
```

The coefficients here are made up; they are not a real fluid.

## Optional uncertainty

When the temperature has a standard deviation, give it as an `rmh_measured` value. The same function
name then gives the value, the standard deviation, a gradient and a note. Both calls side by side:

```fortran
type(rmh_measured) :: t
type(rmh_measured_out) :: out
real(c_double) :: p, grad(1)
character(len=:), allocatable :: why

! plain call                                      ! measured call, same name
status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, 200.0_c_double, p)
t = rmh_measured(200.0_c_double, 0.5_c_double)
status = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, t, out, gradient=grad, message=why)
```

`out%value` has the bits of the plain value; `out%std_dev` is the standard deviation; `out%note` is 0 or
a note code. `rmh_note_text(out%note)` gives the text of a note (`rmh_note_text_t` adds the input name).
Pass `correlation=` with a table to give correlations (one input here, so the table is 1 x 1).
A negative, infinite or NaN `std_dev` gives a status of kind 7 and `message` names `std_dev`; other
errors keep their plain reason. When the temperature plus or minus two standard deviations leaves the
range, the call still succeeds, the result is complete and the note is near_limit. The procedures
in this module have no jump seams, so no output is unavailable. Plain calls do not change.
