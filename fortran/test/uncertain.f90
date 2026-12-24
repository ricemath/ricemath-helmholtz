!> Plain and measured calls of the ancillary functions through the same names. Each line:
!> name, t, u, plain value, value, std_dev, gradient, then "note <text>" or "error <kind> <position>".
!> The coefficient set is made up; it is not a real fluid.
program uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  type(rmh_ancillary_term) :: terms(3)
  real(c_double), parameter :: ts(10) = [100.0_c_double, 100.0_c_double, 200.0_c_double, 200.0_c_double, &
    240.5_c_double, 240.5_c_double, 200.0_c_double, 200.0_c_double, 249.5_c_double, 300.0_c_double]
  real(c_double), parameter :: us(10) = [0.5_c_double, 2.0_c_double, 0.5_c_double, 2.0_c_double, &
    0.5_c_double, 2.0_c_double, 0.0_c_double, -1.0_c_double, 0.5_c_double, 0.5_c_double]
  integer :: i

  terms(1) = rmh_ancillary_term(-4.0_c_double, 1.5_c_double)
  terms(2) = rmh_ancillary_term(1.25_c_double, 2.5_c_double)
  terms(3) = rmh_ancillary_term(0.75_c_double, 1.75_c_double)
  do i = 1, 10
    call row(ts(i), us(i))
  end do
  call correlation_rows()
  write (*, '(a,1x,a)') 'text-unavailable', rmh_note_text(RMH_NOTE_UNAVAILABLE)
  write (*, '(a,1x,a)') 'text-none', 'x' // rmh_note_text(0) // 'x'

contains

  subroutine show(name, plain_status, plain, t, u, status, out, grad, msg)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(in) :: plain_status, status
    real(c_double), intent(in) :: plain, t, u, grad
    character(len=*), intent(in) :: msg
    type(rmh_measured_out), intent(in) :: out
    write (*, '(a,1x,es24.16e3,1x,es24.16e3,1x)', advance='no') name, t, u
    if (plain_status /= 0) then
      write (*, '(a)') 'plain-error'
    else if (status /= 0) then
      write (*, '(a,1x,i0,1x,a)') 'error', rmh_error_position(status), msg
    else
      write (*, '(4(es24.16e3,1x),a)') plain, out%value, out%std_dev, grad, 'note ' // rmh_note_text_t(out%note)
    end if
  end subroutine

  subroutine row(t, u)
    real(c_double), intent(in) :: t, u
    type(rmh_measured) :: m
    type(rmh_measured_out) :: out
    real(c_double) :: plain, g(1)
    character(len=:), allocatable :: msg
    integer(c_int32_t) :: ps, st
    m = rmh_measured(t, u)
    ps = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_pressure', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_ancillary_pressure_dt(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_pressure_dt(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_pressure_dt', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_ancillary_liquid_density(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_liquid_density(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_liquid_density', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_ancillary_liquid_density_dt(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_liquid_density_dt(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_liquid_density_dt', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_ancillary_vapor_density(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_vapor_density(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_vapor_density', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_ancillary_vapor_density_dt(terms, 250.0_c_double, 2.0e6_c_double, t, plain)
    st = rmh_ancillary_vapor_density_dt(terms, 250.0_c_double, 2.0e6_c_double, m, out, gradient=g, message=msg)
    call show('ancillary_vapor_density_dt', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_surface_tension(terms, 250.0_c_double, t, plain)
    st = rmh_surface_tension(terms, 250.0_c_double, m, out, gradient=g, message=msg)
    call show('surface_tension', ps, plain, t, u, st, out, g(1), msg)
    ps = rmh_surface_tension_dt(terms, 250.0_c_double, t, plain)
    st = rmh_surface_tension_dt(terms, 250.0_c_double, m, out, gradient=g, message=msg)
    call show('surface_tension_dt', ps, plain, t, u, st, out, g(1), msg)
  end subroutine

  !> An explicit 1 x 1 identity table equals the omitted table; a table that is not 1 x 1 is rejected.
  subroutine correlation_rows()
    type(rmh_measured) :: m
    type(rmh_measured_out) :: a, b
    real(c_double) :: r1(1, 1), r2(2, 2)
    integer(c_int32_t) :: sa, sb, sc
    m = rmh_measured(200.0_c_double, 0.5_c_double)
    r1 = 1
    r2 = 1
    sa = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, m, a)
    sb = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, m, b, correlation=r1)
    write (*, '(a,1x,l1)') 'correlation-same', sa == 0 .and. sb == 0 .and. a%value == b%value .and. a%std_dev == b%std_dev
    sc = rmh_ancillary_pressure(terms, 250.0_c_double, 2.0e6_c_double, m, b, correlation=r2)
    write (*, '(a,1x,a)') 'correlation-bad', rmh_error_kind_name(sc)
  end subroutine
end program
