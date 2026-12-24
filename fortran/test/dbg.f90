program d
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  real(c_double) :: o
  integer(c_int32_t) :: s
  o = 5
  s = rmh_melting_pressure(0_c_int32_t, 250.0_c_double, o)
  print *, s, o
  s = rmh_melting_pressure(0_c_int32_t, 260.0_c_double, o)
  print *, s, o
end program
