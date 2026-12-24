!> Given input the C library rejects, when a function is called, then the caller gets a status
!> and the process does not stop.
program errors
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  integer :: failures
  type(rmh_fluid) :: fluid
  type(rmh_state_values) :: state
  type(rmh_derivs) :: derivs
  type(rmh_power_term) :: none_terms(0)
  type(rmh_ancillary_term) :: anc(1)
  real(c_double) :: value, nan
  integer(c_int32_t) :: status

  failures = 0
  nan = transfer(int(z'7FF8000000000000', c_int64_t), 1.0_c_double)

  ! A small made-up model, not a real substance.
  fluid%t_red = 1; fluid%rho_red = 1; fluid%r = 8.314_c_double; fluid%molar_mass = 0.02_c_double
  fluid%t_crit = 1; fluid%p_crit = 1; fluid%rho_crit = 1; fluid%rho_max = 5
  allocate (fluid%power(1))
  fluid%power(1) = rmh_power_term(0.1_c_double, 1, 1.0_c_double, 0, 0.0_c_double)

  ! Given a negative temperature, when state is called, then kind 1 names the temperature input.
  state%p = 42
  status = rmh_state(fluid, -1.0_c_double, 1.0_c_double, state)
  call check(status /= 0, 'negative temperature gives a status')
  call check(rmh_error_kind(status) == RMH_INVALID_INPUT, 'the kind is invalid_input')
  call check(rmh_error_kind_name(status) == 'invalid_input', 'the kind name reads invalid_input')
  call check(rmh_error_position(status) >= 1, 'the error names an input position')
  call check(.not. (state%p < 42 .or. state%p > 42),'the output is unchanged after an error')

  ! Given a NaN density, when state is called, then the call fails with a status.
  status = rmh_state(fluid, 1.0_c_double, nan, state)
  call check(status /= 0 .and. rmh_error_kind(status) == RMH_INVALID_INPUT, 'NaN density is rejected')

  ! Given a model with no terms at all, when a sum is evaluated, then the call returns a status.
  status = rmh_power_terms(none_terms, 1.0_c_double, 1.0_c_double, derivs)
  call check(rmh_error_kind(status) >= 0, 'an empty term list returns without stopping')

  ! Given an invalid ancillary temperature, when called, then the caller gets an error.
  anc(1) = rmh_ancillary_term(1.0_c_double, 1.0_c_double)
  status = rmh_ancillary_pressure(anc, 1.0_c_double, 1.0_c_double, -5.0_c_double, value)
  call check(status /= 0, 'negative ancillary temperature gives a status')

  ! Given an unset (zero) model, when a function is called, then the call returns a status.
  block
    type(rmh_fluid) :: blank
    status = rmh_virial_b(blank, 300.0_c_double, value)
    call check(status /= 0, 'a blank model is rejected')
  end block

  ! Given a good call, when it succeeds, then the status is 0 and the kind name is ok.
  ! (The made-up model has no ideal part, so the state call has no value; an ancillary call is used.)
  status = rmh_ancillary_pressure(anc, 2.0_c_double, 1.0_c_double, 1.0_c_double, value)
  call check(status == 0, 'a valid call succeeds')
  call check(rmh_error_kind_name(0_c_int32_t) == 'ok', 'kind name of 0 is ok')
  call check(len(rmh_version()) > 0, 'the version text is not empty')

  if (failures /= 0) then
    print '(a,i0,a)', 'errors: ', failures, ' checks failed'
    error stop 1
  end if
  print '(a)', 'errors: all checks passed'

contains

  subroutine check(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', text
    end if
  end subroutine

end program errors
