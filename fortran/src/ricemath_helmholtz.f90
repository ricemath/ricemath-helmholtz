!> Fortran interface to the helmholtz C library (double precision).
!> Every function returns a status: 0 is success, any other value is an error code.
!> On an error the output argument is not changed.
module ricemath_helmholtz
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz_c
  implicit none

  !> A fluid model: reduction constants plus the terms of the ideal and residual parts.
  type :: rmh_fluid
    real(c_double) :: t_red = 0, rho_red = 0, r = 0, molar_mass = 0
    real(c_double) :: t_crit = 0, p_crit = 0, rho_crit = 0, rho_max = 0
    real(c_double) :: a1 = 0, a2 = 0, c = 0
    type(rmh_ideal_power), allocatable :: ideal_power(:)
    type(rmh_planck_einstein), allocatable :: planck(:)
    type(rmh_power_term), allocatable :: power(:)
    type(rmh_gauss_term), allocatable :: gauss(:)
    type(rmh_nonanalytic_term), allocatable :: nonanalytic(:)
  end type

  !> The ideal part of a model, for rmh_alpha0.
  type :: rmh_ideal
    real(c_double) :: a1 = 0, a2 = 0, c = 0
    type(rmh_ideal_power), allocatable :: power(:)
    type(rmh_planck_einstein), allocatable :: planck(:)
  end type

  !> The residual part of a model, for rmh_alphar.
  type :: rmh_residual
    type(rmh_power_term), allocatable :: power(:)
    type(rmh_gauss_term), allocatable :: gauss(:)
    type(rmh_nonanalytic_term), allocatable :: nonanalytic(:)
  end type

  !> One pair of components for rmh_departure: the factor f and its power and GERG terms.
  type :: rmh_departure_pair
    real(c_double) :: f = 0
    type(rmh_power_term), allocatable :: power(:)
    type(rmh_gerg_term), allocatable :: gerg(:)
  end type

  real(c_double), target, save :: nil_slot(2) = 0

  interface loc_of
    module procedure loc_ideal_power, loc_planck, loc_power, loc_gauss, loc_nonanalytic, loc_double_exp, &
      loc_ancillary
  end interface

  ! Same-name generics: a plain call and a measured call share one name.
  interface rmh_ancillary_pressure
    module procedure rmh_ancillary_pressure, rmh_ancillary_pressure_m
  end interface
  interface rmh_ancillary_pressure_dt
    module procedure rmh_ancillary_pressure_dt, rmh_ancillary_pressure_dt_m
  end interface
  interface rmh_ancillary_liquid_density
    module procedure rmh_ancillary_liquid_density, rmh_ancillary_liquid_density_m
  end interface
  interface rmh_ancillary_liquid_density_dt
    module procedure rmh_ancillary_liquid_density_dt, rmh_ancillary_liquid_density_dt_m
  end interface
  interface rmh_ancillary_vapor_density
    module procedure rmh_ancillary_vapor_density, rmh_ancillary_vapor_density_m
  end interface
  interface rmh_ancillary_vapor_density_dt
    module procedure rmh_ancillary_vapor_density_dt, rmh_ancillary_vapor_density_dt_m
  end interface
  interface rmh_surface_tension
    module procedure rmh_surface_tension, rmh_surface_tension_m
  end interface
  interface rmh_surface_tension_dt
    module procedure rmh_surface_tension_dt, rmh_surface_tension_dt_m
  end interface

contains

  ! ---- pointers to term arrays (an aligned non-null pointer for an empty array, as the C library requires) ----
  function loc_ideal_power(a) result(p)
    type(rmh_ideal_power), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_planck(a) result(p)
    type(rmh_planck_einstein), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_power(a) result(p)
    type(rmh_power_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_gerg(a) result(p)
    type(rmh_gerg_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_gauss(a) result(p)
    type(rmh_gauss_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_nonanalytic(a) result(p)
    type(rmh_nonanalytic_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_double_exp(a) result(p)
    type(rmh_double_exp_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function
  function loc_ancillary(a) result(p)
    type(rmh_ancillary_term), intent(in), target :: a(:)
    type(c_ptr) :: p
    p = c_loc(nil_slot)
    if (size(a) > 0) p = c_loc(a(1))
  end function

  ! ---- conversion of the Fortran model types to the C layout ----
  subroutine ideal_to_c(src, dst)
    type(rmh_ideal), intent(in), target :: src
    type(rmh_c_ideal), intent(inout) :: dst
    dst%a1 = src%a1
    dst%a2 = src%a2
    dst%c = src%c
    dst%power = c_null_ptr
    dst%power_len = 0
    dst%planck = c_null_ptr
    dst%planck_len = 0
    if (allocated(src%power)) then
      dst%power = loc_of(src%power)
      dst%power_len = size(src%power, kind=c_size_t)
    end if
    if (allocated(src%planck)) then
      dst%planck = loc_of(src%planck)
      dst%planck_len = size(src%planck, kind=c_size_t)
    end if
  end subroutine

  subroutine residual_to_c(src, dst)
    type(rmh_residual), intent(in), target :: src
    type(rmh_c_residual), intent(inout) :: dst
    dst%power = c_null_ptr
    dst%power_len = 0
    dst%gauss = c_null_ptr
    dst%gauss_len = 0
    dst%nonanalytic = c_null_ptr
    dst%nonanalytic_len = 0
    if (allocated(src%power)) then
      dst%power = loc_of(src%power)
      dst%power_len = size(src%power, kind=c_size_t)
    end if
    if (allocated(src%gauss)) then
      dst%gauss = loc_of(src%gauss)
      dst%gauss_len = size(src%gauss, kind=c_size_t)
    end if
    if (allocated(src%nonanalytic)) then
      dst%nonanalytic = loc_of(src%nonanalytic)
      dst%nonanalytic_len = size(src%nonanalytic, kind=c_size_t)
    end if
  end subroutine

  subroutine fluid_to_c(src, dst)
    type(rmh_fluid), intent(in), target :: src
    type(rmh_c_fluid), intent(inout) :: dst
    dst%t_red = src%t_red
    dst%rho_red = src%rho_red
    dst%r = src%r
    dst%molar_mass = src%molar_mass
    dst%t_crit = src%t_crit
    dst%p_crit = src%p_crit
    dst%rho_crit = src%rho_crit
    dst%rho_max = src%rho_max
    dst%ideal%a1 = src%a1
    dst%ideal%a2 = src%a2
    dst%ideal%c = src%c
    dst%ideal%power = c_null_ptr
    dst%ideal%power_len = 0
    dst%ideal%planck = c_null_ptr
    dst%ideal%planck_len = 0
    dst%residual%power = c_null_ptr
    dst%residual%power_len = 0
    dst%residual%gauss = c_null_ptr
    dst%residual%gauss_len = 0
    dst%residual%nonanalytic = c_null_ptr
    dst%residual%nonanalytic_len = 0
    if (allocated(src%ideal_power)) then
      dst%ideal%power = loc_of(src%ideal_power)
      dst%ideal%power_len = size(src%ideal_power, kind=c_size_t)
    end if
    if (allocated(src%planck)) then
      dst%ideal%planck = loc_of(src%planck)
      dst%ideal%planck_len = size(src%planck, kind=c_size_t)
    end if
    if (allocated(src%power)) then
      dst%residual%power = loc_of(src%power)
      dst%residual%power_len = size(src%power, kind=c_size_t)
    end if
    if (allocated(src%gauss)) then
      dst%residual%gauss = loc_of(src%gauss)
      dst%residual%gauss_len = size(src%gauss, kind=c_size_t)
    end if
    if (allocated(src%nonanalytic)) then
      dst%residual%nonanalytic = loc_of(src%nonanalytic)
      dst%residual%nonanalytic_len = size(src%nonanalytic, kind=c_size_t)
    end if
  end subroutine

  ! ---- error helpers ----
  !> The kind of an error code: 0 ok, 1 invalid input, 2 no value, 3 no convergence, 4 null pointer, 5 panic, 6 unknown.
  function rmh_error_kind(status) result(kind)
    integer(c_int32_t), intent(in) :: status
    integer(c_int32_t) :: kind
    kind = c_error_kind(status)
  end function

  !> The position (starting at 1) of the input that caused the error, or 0 when the error names no input.
  function rmh_error_position(status) result(position)
    integer(c_int32_t), intent(in) :: status
    integer(c_int32_t) :: position
    position = 0
    if (status >= 256) position = status / 256
  end function

  function c_string(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    text = ''
    if (.not. c_associated(p)) return
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    text = repeat(' ', n)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function

  !> The name of the error kind, for example "invalid_input".
  function rmh_error_kind_name(status) result(name)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: name
    name = c_string(c_error_kind_name(status))
  end function

  !> The version text of the C library.
  function rmh_version() result(text)
    character(len=:), allocatable :: text
    text = c_string(c_version())
  end function

  ! ---- the ideal and residual parts and the term sums ----
  function rmh_alpha0(ideal, delta, tau, out) result(status)
    type(rmh_ideal), intent(in), target :: ideal
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_ideal) :: c
    call ideal_to_c(ideal, c)
    status = c_alpha0(c, delta, tau, out, c_null_ptr)
  end function

  function rmh_alphar(residual, delta, tau, out) result(status)
    type(rmh_residual), intent(in), target :: residual
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_residual) :: c
    call residual_to_c(residual, c)
    status = c_alphar(c, delta, tau, out, c_null_ptr)
  end function

  function rmh_power_terms(terms, delta, tau, out) result(status)
    type(rmh_power_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_power_terms(loc_of(terms), size(terms, kind=c_size_t), delta, tau, out, c_null_ptr)
  end function

  function rmh_gauss_terms(terms, delta, tau, out) result(status)
    type(rmh_gauss_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_gauss_terms(loc_of(terms), size(terms, kind=c_size_t), delta, tau, out, c_null_ptr)
  end function

  function rmh_nonanalytic_terms(terms, delta, tau, out) result(status)
    type(rmh_nonanalytic_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_nonanalytic_terms(loc_of(terms), size(terms, kind=c_size_t), delta, tau, out, c_null_ptr)
  end function

  function rmh_double_exp_terms(terms, delta, tau, out) result(status)
    type(rmh_double_exp_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: delta, tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_double_exp_terms(loc_of(terms), size(terms, kind=c_size_t), delta, tau, out, c_null_ptr)
  end function

  function rmh_sinh_cosh_terms(sinh_terms, cosh_terms, tau, out) result(status)
    type(rmh_planck_einstein), intent(in), target :: sinh_terms(:), cosh_terms(:)
    real(c_double), intent(in) :: tau
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_sinh_cosh_terms(loc_of(sinh_terms), size(sinh_terms, kind=c_size_t), loc_of(cosh_terms), &
                               size(cosh_terms, kind=c_size_t), tau, out, c_null_ptr)
  end function

  ! ---- ancillary equations ----
  function rmh_ancillary_pressure(terms, t_crit, p_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, p_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3(loc_of(terms), size(terms, kind=c_size_t), t_crit, p_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_liquid_density(terms, t_crit, rho_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, rho_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3_liquid(loc_of(terms), size(terms, kind=c_size_t), t_crit, rho_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_vapor_density(terms, t_crit, rho_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, rho_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3_vapor(loc_of(terms), size(terms, kind=c_size_t), t_crit, rho_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_pressure_dt(terms, t_crit, p_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, p_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3_p_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, p_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_liquid_density_dt(terms, t_crit, rho_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, rho_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3_l_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, rho_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_vapor_density_dt(terms, t_crit, rho_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, rho_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_anc3_v_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, rho_crit, t, out, c_null_ptr)
  end function

  function rmh_surface_tension(terms, t_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_surface_tension(loc_of(terms), size(terms, kind=c_size_t), t_crit, t, out, c_null_ptr)
  end function

  function rmh_surface_tension_dt(terms, t_crit, t, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_surface_tension_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, t, out, c_null_ptr)
  end function

  function rmh_ancillary_temperature(terms, t_crit, p_crit, t_min, p, out) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, p_crit, t_min, p
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_ancillary_temperature(loc_of(terms), size(terms, kind=c_size_t), t_crit, p_crit, t_min, p, out, &
                                     c_null_ptr)
  end function

  ! ---- fluid functions ----
  function rmh_state(fluid, t, rho, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, rho
    type(rmh_state_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_state(c, t, rho, out, c_null_ptr)
  end function

  function rmh_state_derived(fluid, t, rho, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, rho
    type(rmh_state_derived_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_state_derived(c, t, rho, out, c_null_ptr)
  end function

  function rmh_density_pt(fluid, p, t, phase, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, t
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_density_pt(c, p, t, phase, out, c_null_ptr)
  end function

  function rmh_flash_pt(fluid, p, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, t
    type(rmh_flash_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_pt(c, p, t, out, c_null_ptr)
  end function

  function rmh_saturation_t(fluid, t, rho_l0, vapor_start, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, rho_l0, vapor_start
    type(rmh_saturation_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_t(c, t, rho_l0, vapor_start, out, c_null_ptr)
  end function

  function rmh_saturation_p(fluid, p, t0, rho_l0, vapor_start, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, t0, rho_l0, vapor_start
    type(rmh_saturation_p_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_p(c, p, t0, rho_l0, vapor_start, out, c_null_ptr)
  end function

  function rmh_virial_b(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_virial_b(c, t, out, c_null_ptr)
  end function

  function rmh_virial_c(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_virial_c(c, t, out, c_null_ptr)
  end function

  function rmh_virial_b_dt(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_virial_b_dt(c, t, out, c_null_ptr)
  end function

  function rmh_joule_thomson_zero_density(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_jt_zero(c, t, out, c_null_ptr)
  end function

  function rmh_boyle_temperature(fluid, t_lo, t_hi, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t_lo, t_hi
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_boyle(c, t_lo, t_hi, out, c_null_ptr)
  end function

  function rmh_joule_thomson_inversion_zero_density(fluid, t_lo, t_hi, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t_lo, t_hi
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_jt_inversion(c, t_lo, t_hi, out, c_null_ptr)
  end function

  function rmh_spinodal_densities(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    type(rmh_spinodal), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_spinodal(c, t, out, c_null_ptr)
  end function

  function rmh_critical_point(fluid, t0, rho0, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t0, rho0
    type(rmh_critical_point_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_critical_point(c, t0, rho0, out, c_null_ptr)
  end function

  function rmh_saturation_t_from_spinodal(fluid, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t
    type(rmh_saturation_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_t_from_spinodal(c, t, out, c_null_ptr)
  end function

  function rmh_saturation_t_from_ancillary(fluid, liquid, vapor, t, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    type(rmh_ancillary_term), intent(in), target :: liquid(:), vapor(:)
    real(c_double), intent(in) :: t
    type(rmh_saturation_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_t_from_ancillary(c, loc_of(liquid), size(liquid, kind=c_size_t), loc_of(vapor), &
                                           size(vapor, kind=c_size_t), t, out, c_null_ptr)
  end function

  function rmh_saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    type(rmh_ancillary_term), intent(in), target :: pressure(:), liquid(:), vapor(:)
    real(c_double), intent(in) :: t_min, p
    type(rmh_saturation_p_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_p_from_ancillary(c, loc_of(pressure), size(pressure, kind=c_size_t), loc_of(liquid), &
                                           size(liquid, kind=c_size_t), loc_of(vapor), &
                                           size(vapor, kind=c_size_t), t_min, p, out, c_null_ptr)
  end function

  function rmh_vaporization(fluid, t, rho_l0, rho_v0, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, rho_l0, rho_v0
    type(rmh_vaporization_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_vaporization(c, t, rho_l0, rho_v0, out, c_null_ptr)
  end function

  function rmh_saturation_slopes(fluid, t, liquid0, vapor0, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, liquid0, vapor0
    type(rmh_saturation_slopes_values), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_saturation_slopes(c, t, liquid0, vapor0, out, c_null_ptr)
  end function

  function rmh_flash_ph(fluid, p, h, t_lo, t_hi, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, h, t_lo, t_hi
    type(rmh_px_flash), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_ph(c, p, h, t_lo, t_hi, out, c_null_ptr)
  end function

  function rmh_flash_ps(fluid, p, s, t_lo, t_hi, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, s, t_lo, t_hi
    type(rmh_px_flash), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_ps(c, p, s, t_lo, t_hi, out, c_null_ptr)
  end function

  function rmh_flash_tq(fluid, t, quality, rho_l0, vapor_start, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, quality, rho_l0, vapor_start
    type(rmh_quality_flash), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_tq(c, t, quality, rho_l0, vapor_start, out, c_null_ptr)
  end function

  function rmh_flash_pq(fluid, p, quality, t0, rho_l0, vapor_start, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: p, quality, t0, rho_l0, vapor_start
    type(rmh_quality_flash), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_pq(c, p, quality, t0, rho_l0, vapor_start, out, c_null_ptr)
  end function

  function rmh_flash_trho(fluid, t, rho, rho_l0, vapor_start, out) result(status)
    type(rmh_fluid), intent(in), target :: fluid
    real(c_double), intent(in) :: t, rho, rho_l0, vapor_start
    type(rmh_density_flash), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_c_fluid) :: c
    call fluid_to_c(fluid, c)
    status = c_flash_trho(c, t, rho, rho_l0, vapor_start, out, c_null_ptr)
  end function


  !> Water viscosity in Pa s from t in K and rho in kg/m3 (no critical enhancement).
  function rmh_water_viscosity(t, rho, out) result(status)
    real(c_double), intent(in) :: t, rho
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_water_viscosity(t, rho, out, c_null_ptr)
  end function

  !> Water viscosity in Pa s with the critical enhancement; drho_dp and drho_dp_ref in kg/m3/Pa.
  function rmh_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref, out) result(status)
    real(c_double), intent(in) :: t, rho, drho_dp, drho_dp_ref
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref, out, c_null_ptr)
  end function

  !> Water thermal conductivity in W/m/K from t in K and rho in kg/m3 (no critical enhancement).
  function rmh_water_conductivity(t, rho, out) result(status)
    real(c_double), intent(in) :: t, rho
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_water_conductivity(t, rho, out, c_null_ptr)
  end function

  !> Water thermal conductivity in W/m/K with the critical enhancement.
  function rmh_water_conductivity_enhanced(t, rho, critical, out) result(status)
    real(c_double), intent(in) :: t, rho
    type(rmh_water_conductivity_critical), intent(in) :: critical
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_water_conductivity_enhanced(t, rho, critical, out, c_null_ptr)
  end function

  !> Melting pressure in Pa of an ice form (0 Ih, 1 III, 2 V, 3 VI, 4 VII) at t in K.
  function rmh_melting_pressure(ice, t, out) result(status)
    integer(c_int32_t), intent(in) :: ice
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_melting_pressure(ice, t, out, c_null_ptr)
  end function

  !> Temperature range in K (lo, hi) of the melting curve of an ice form.
  function rmh_melting_range(ice, out) result(status)
    integer(c_int32_t), intent(in) :: ice
    type(rmh_melting_range_values), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_melting_range(ice, out, c_null_ptr)
  end function

  !> Sublimation pressure in Pa of ice Ih at t in K.
  function rmh_sublimation_pressure(t, out) result(status)
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out

    integer(c_int32_t) :: status
    status = c_sublimation_pressure(t, out, c_null_ptr)
  end function

  !> Reducing temperature (K) and density (mol/m3) of a mixture by the GERG-2008 rules.
  !> x: mole fractions; pure: critical values of the n components; pairs: n(n-1)/2 pair values.
  !> dt_dx and drho_dx (size n) get the composition derivatives. On an error nothing changes.
  function rmh_reducing_gerg(x, pure, pairs, dt_dx, drho_dx, out) result(status)
    real(c_double), intent(in) :: x(:)
    type(rmh_pure_critical), intent(in) :: pure(:)
    type(rmh_gerg_pair), intent(in) :: pairs(:)
    real(c_double), intent(inout) :: dt_dx(:), drho_dx(:)
    type(rmh_reducing), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_reducing_gerg(x, pure, int(size(x), c_size_t), pairs, int(size(pairs), c_size_t), dt_dx, drho_dx, out, c_null_ptr)
  end function

  !> Reducing temperature (K) and density (mol/m3) of a mixture by the Lemmon-Jacobsen rules.
  !> Same arguments as rmh_reducing_gerg, with pairs of type rmh_lj_pair.
  function rmh_reducing_lj(x, pure, pairs, dt_dx, drho_dx, out) result(status)
    real(c_double), intent(in) :: x(:)
    type(rmh_pure_critical), intent(in) :: pure(:)
    type(rmh_lj_pair), intent(in) :: pairs(:)
    real(c_double), intent(inout) :: dt_dx(:), drho_dx(:)
    type(rmh_reducing), intent(inout) :: out
    integer(c_int32_t) :: status
    status = c_reducing_lj(x, pure, int(size(x), c_size_t), pairs, int(size(pairs), c_size_t), dt_dx, drho_dx, out, c_null_ptr)
  end function

  !> Departure energy of a mixture and its derivatives (rmh_derivs) at reduced density delta and
  !> inverse reduced temperature tau. x: mole fractions; pairs: n(n-1)/2 pairs; dx (size n) gets the
  !> composition derivatives. On an error nothing changes.
  function rmh_departure(x, pairs, delta, tau, dx, out) result(status)
    real(c_double), intent(in) :: x(:), delta, tau
    type(rmh_departure_pair), intent(in), target :: pairs(:)
    real(c_double), intent(inout) :: dx(:)
    type(rmh_derivs), intent(inout) :: out
    integer(c_int32_t) :: status
    type(rmh_departure_pair_c), allocatable :: cp(:)
    integer :: i
    allocate (cp(size(pairs)))
    do i = 1, size(pairs)
      cp(i)%f = pairs(i)%f
      cp(i)%power = loc_of(pairs(i)%power)
      cp(i)%power_len = int(size(pairs(i)%power), c_size_t)
      cp(i)%gerg = loc_gerg(pairs(i)%gerg)
      cp(i)%gerg_len = int(size(pairs(i)%gerg), c_size_t)
    end do
    status = c_departure(x, int(size(x), c_size_t), cp, int(size(cp), c_size_t), delta, tau, dx, out, c_null_ptr)
  end function

  ! ---- measured calls ----
  !> The text of a note code, for example "near_limit: t". Empty text for no note.
  function rmh_note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = c_string(c_note_text(note))
  end function

  !> The note text of the C library; when the note names an input, the input name follows.
  !> Every in-scope procedure has one measured input, the temperature t.
  function rmh_note_text_t(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = rmh_note_text(note)
    if (note >= 256) text = text // ' (input: t)'
  end function

  !> The readable message of an error detail: the field name, then the reason.
  function detail_message(detail, status) result(text)
    type(rmh_error_detail_c), intent(in) :: detail
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: text
    integer :: i, nf, nr
    nf = 0
    do i = 1, 32
      if (detail%field(i) == c_null_char) exit
      nf = i
    end do
    nr = 0
    do i = 1, 128
      if (detail%reason(i) == c_null_char) exit
      nr = i
    end do
    text = ''
    if (status == 0) return
    text = repeat(' ', nf)
    do i = 1, nf
      text(i:i) = detail%field(i)
    end do
    text = text // ': '
    text = text // repeat(' ', nr)
    do i = 1, nr
      text(len(text) - nr + i:len(text) - nr + i) = detail%reason(i)
    end do
  end function

  !> Copies an optional square correlation table into row-major order; null pointer when absent.
  subroutine corr_rowmajor(correlation, flat, ptr)
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), target :: flat(1)
    type(c_ptr), intent(inout) :: ptr
    ptr = c_null_ptr
    flat = 1
    if (present(correlation)) then
      if (size(correlation, 1) == 1 .and. size(correlation, 2) == 1) then
        flat(1) = correlation(1, 1)
        ptr = c_loc(flat)
      else
        flat(1) = -1   ! a wrong-sized table: the C library rejects it as a bad correlation
        ptr = c_loc(flat)
      end if
    end if
  end subroutine

  !> Measured form of rmh_ancillary_pressure: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_pressure_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_pressure(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_ancillary_pressure_dt: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_pressure_dt_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_pressure_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_ancillary_liquid_density: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_liquid_density_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_liquid_density(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_ancillary_liquid_density_dt: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_liquid_density_dt_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_liquid_density_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_ancillary_vapor_density: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_vapor_density_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_vapor_density(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_ancillary_vapor_density_dt: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_ancillary_vapor_density_dt_m(terms, t_crit, y_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit, y_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_ancillary_vapor_density_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, y_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_surface_tension: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_surface_tension_m(terms, t_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_surface_tension(loc_of(terms), size(terms, kind=c_size_t), t_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

  !> Measured form of rmh_surface_tension_dt: one measured temperature, an optional correlation table, an optional gradient.
  function rmh_surface_tension_dt_m(terms, t_crit, t, out, correlation, gradient, message) result(status)
    type(rmh_ancillary_term), intent(in), target :: terms(:)
    real(c_double), intent(in) :: t_crit
    type(rmh_measured), intent(in) :: t
    type(rmh_measured_out), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(inout), optional :: gradient(:)
    character(len=:), allocatable, intent(inout), optional :: message
    integer(c_int32_t) :: status
    real(c_double), target :: flat(1)
    real(c_double) :: g(1)
    type(c_ptr) :: cp
    type(rmh_measured_out) :: tmp
    type(rmh_error_detail_c), target :: detail
    call corr_rowmajor(correlation, flat, cp)
    status = c_p_surface_tension_dt(loc_of(terms), size(terms, kind=c_size_t), t_crit, [t%value], [t%std_dev], cp, tmp, g, c_loc(detail))
    if (present(message)) message = detail_message(detail, status)
    if (status == 0) then
      out = tmp
      if (present(gradient)) then
        if (size(gradient) >= 1) gradient(1) = g(1)
      end if
    end if
  end function

end module ricemath_helmholtz
