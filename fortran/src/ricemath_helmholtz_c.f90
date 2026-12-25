!> Raw iso_c_binding view of capi/include/ricemath_helmholtz.h (double precision).
!> Most callers use the module ricemath_helmholtz instead.
module ricemath_helmholtz_c
  use, intrinsic :: iso_c_binding
  implicit none

  integer(c_int32_t), parameter :: RMH_OK = 0, RMH_INVALID_INPUT = 1, RMH_NO_VALUE = 2, &
                                   RMH_NO_CONVERGENCE = 3, RMH_NULL_POINTER = 4, RMH_PANIC = 5, &
                                   RMH_UNKNOWN_ERROR = 6, RMH_MAX_TERMS = 64
  integer(c_int32_t), parameter :: RMH_PHASE_LIQUID = 0, RMH_PHASE_VAPOR = 1, RMH_PHASE_STABLE = 2

  type, bind(c) :: rmh_ideal_power
    real(c_double) :: n, t
  end type
  type, bind(c) :: rmh_planck_einstein
    real(c_double) :: v, theta
  end type
  type, bind(c) :: rmh_power_term
    real(c_double) :: n
    integer(c_int32_t) :: d
    real(c_double) :: t
    integer(c_int32_t) :: l
    real(c_double) :: gamma
  end type
  type, bind(c) :: rmh_gauss_term
    real(c_double) :: n
    integer(c_int32_t) :: d
    real(c_double) :: t, eta, beta, gamma, epsilon
  end type
  type, bind(c) :: rmh_nonanalytic_term
    real(c_double) :: n, a, b, beta, big_a, big_b, big_c, big_d
  end type
  type, bind(c) :: rmh_double_exp_term
    real(c_double) :: n
    integer(c_int32_t) :: d
    real(c_double) :: t
    integer(c_int32_t) :: ld
    real(c_double) :: gd
    integer(c_int32_t) :: lt
    real(c_double) :: gt
  end type
  type, bind(c) :: rmh_ancillary_term
    real(c_double) :: n, t
  end type


  !> Measured number: a value and its standard deviation (layout of rm_measured).
  type, bind(c) :: rmh_measured
    real(c_double) :: value = 0, std_dev = 0
  end type
  !> Measured output: value, standard deviation and a note code (layout of rm_measured_out).
  type, bind(c) :: rmh_measured_out
    real(c_double) :: value = 0, std_dev = 0
    integer(c_int32_t) :: note = 0
  end type
  !> Error detail of the C library (layout of rm_helmholtz_error_detail).
  type, bind(c) :: rmh_error_detail_c
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type
  integer(c_int32_t), parameter :: RMH_BAD_STD_DEV = 7, RMH_BAD_CORRELATION = 8, RMH_UNAVAILABLE = 9
  integer(c_int32_t), parameter :: RMH_NOTE_NEAR_LIMIT = 1, RMH_NOTE_UNAVAILABLE = 2

  type, bind(c) :: rmh_c_ideal
    real(c_double) :: a1, a2, c
    type(c_ptr) :: power
    integer(c_size_t) :: power_len
    type(c_ptr) :: planck
    integer(c_size_t) :: planck_len
  end type
  type, bind(c) :: rmh_c_residual
    type(c_ptr) :: power
    integer(c_size_t) :: power_len
    type(c_ptr) :: gauss
    integer(c_size_t) :: gauss_len
    type(c_ptr) :: nonanalytic
    integer(c_size_t) :: nonanalytic_len
  end type
  type, bind(c) :: rmh_c_fluid
    real(c_double) :: t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max
    type(rmh_c_ideal) :: ideal
    type(rmh_c_residual) :: residual
  end type

  type, bind(c) :: rmh_derivs
    real(c_double) :: a, a_d, a_t, a_dd, a_dt, a_tt
  end type
  type, bind(c) :: rmh_state_values
    real(c_double) :: p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi
  end type
  type, bind(c) :: rmh_saturation_values
    real(c_double) :: p, rho_l, rho_v
    integer(c_int32_t) :: iterations
  end type
  type, bind(c) :: rmh_saturation_p_values
    real(c_double) :: t, rho_l, rho_v
    integer(c_int32_t) :: iterations
  end type
  type, bind(c) :: rmh_flash_values
    integer(c_int32_t) :: phase
    real(c_double) :: rho
    type(rmh_state_values) :: state
  end type
  type, bind(c) :: rmh_state_derived_values
    real(c_double) :: kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic
  end type
  type, bind(c) :: rmh_vaporization_values
    type(rmh_saturation_values) :: sat
    real(c_double) :: dh, ds, dp_dt
  end type
  type, bind(c) :: rmh_saturation_slopes_values
    type(rmh_vaporization_values) :: vap
    real(c_double) :: drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v
  end type
  type, bind(c) :: rmh_px_flash
    real(c_double) :: t, rho, quality
  end type
  type, bind(c) :: rmh_quality_flash
    real(c_double) :: t, p, rho_l, rho_v, rho, u, h, s
  end type
  type, bind(c) :: rmh_density_flash
    integer(c_int32_t) :: phase
    real(c_double) :: quality
    type(rmh_state_values) :: state
    type(rmh_quality_flash) :: flash
  end type
  type, bind(c) :: rmh_spinodal
    real(c_double) :: rho_v, rho_l
  end type
  type, bind(c) :: rmh_critical_point_values
    real(c_double) :: t, rho, p
    integer(c_int32_t) :: iterations
  end type

  interface
    function c_error_kind(code) bind(c, name="rm_helmholtz_error_kind") result(r)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function
    function c_error_kind_name(code) bind(c, name="rm_helmholtz_error_kind_name") result(r)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function
    function c_version() bind(c, name="rm_helmholtz_version") result(r)
      import :: c_ptr
      type(c_ptr) :: r
    end function
    function c_strlen(s) bind(c, name="strlen") result(n)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: s
      integer(c_size_t) :: n
    end function

    function c_alpha0(x, delta, tau, out, detail) bind(c, name="rm_helmholtz_alpha0") result(r)
      import
      type(rmh_c_ideal), intent(in) :: x
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_alphar(x, delta, tau, out, detail) bind(c, name="rm_helmholtz_alphar") result(r)
      import
      type(rmh_c_residual), intent(in) :: x
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_power_terms(terms, n, delta, tau, out, detail) bind(c, name="rm_helmholtz_power_terms") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_gauss_terms(terms, n, delta, tau, out, detail) bind(c, name="rm_helmholtz_gauss_terms") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_nonanalytic_terms(terms, n, delta, tau, out, detail) &
        bind(c, name="rm_helmholtz_nonanalytic_terms") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_double_exp_terms(terms, n, delta, tau, out, detail) &
        bind(c, name="rm_helmholtz_double_exp_terms") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: delta, tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_sinh_cosh_terms(sinh, ns, cosh, nc, tau, out, detail) &
        bind(c, name="rm_helmholtz_sinh_cosh_terms") result(r)
      import
      type(c_ptr), value :: sinh, cosh
      integer(c_size_t), value :: ns, nc
      real(c_double), value :: tau
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function

    ! Ancillary functions with (terms, n, t_crit, y_crit, t): three scalars.
    function c_anc3(terms, n, a, b, c, out, detail) bind(c, name="rm_helmholtz_ancillary_pressure") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_anc3_liquid(terms, n, a, b, c, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_liquid_density") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_anc3_vapor(terms, n, a, b, c, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_vapor_density") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_anc3_p_dt(terms, n, a, b, c, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_pressure_dt") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_anc3_l_dt(terms, n, a, b, c, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_liquid_density_dt") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_anc3_v_dt(terms, n, a, b, c, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_vapor_density_dt") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: a, b, c
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_surface_tension(terms, n, t_crit, t, out, detail) &
        bind(c, name="rm_helmholtz_surface_tension") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_surface_tension_dt(terms, n, t_crit, t, out, detail) &
        bind(c, name="rm_helmholtz_surface_tension_dt") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_ancillary_temperature(terms, n, t_crit, p_crit, t_min, p, out, detail) &
        bind(c, name="rm_helmholtz_ancillary_temperature") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, p_crit, t_min, p
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function

    function c_state(f, t, rho, out, detail) bind(c, name="rm_helmholtz_state") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, rho
      type(rmh_state_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_state_derived(f, t, rho, out, detail) bind(c, name="rm_helmholtz_state_derived") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, rho
      type(rmh_state_derived_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_density_pt(f, p, t, phase, out, detail) bind(c, name="rm_helmholtz_density_pt") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, t
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_pt(f, p, t, out, detail) bind(c, name="rm_helmholtz_flash_pt") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, t
      type(rmh_flash_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_t(f, t, rho_l0, vapor_start, out, detail) bind(c, name="rm_helmholtz_saturation_t") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, rho_l0, vapor_start
      type(rmh_saturation_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_p(f, p, t0, rho_l0, vapor_start, out, detail) bind(c, name="rm_helmholtz_saturation_p") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, t0, rho_l0, vapor_start
      type(rmh_saturation_p_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_virial_b(f, t, out, detail) bind(c, name="rm_helmholtz_virial_b") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_virial_c(f, t, out, detail) bind(c, name="rm_helmholtz_virial_c") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_virial_b_dt(f, t, out, detail) bind(c, name="rm_helmholtz_virial_b_dt") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_jt_zero(f, t, out, detail) bind(c, name="rm_helmholtz_joule_thomson_zero_density") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_boyle(f, t_lo, t_hi, out, detail) bind(c, name="rm_helmholtz_boyle_temperature") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t_lo, t_hi
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_jt_inversion(f, t_lo, t_hi, out, detail) &
        bind(c, name="rm_helmholtz_joule_thomson_inversion_zero_density") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t_lo, t_hi
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_spinodal(f, t, out, detail) bind(c, name="rm_helmholtz_spinodal_densities") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      type(rmh_spinodal), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_critical_point(f, t0, rho0, out, detail) bind(c, name="rm_helmholtz_critical_point") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t0, rho0
      type(rmh_critical_point_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_t_from_spinodal(f, t, out, detail) &
        bind(c, name="rm_helmholtz_saturation_t_from_spinodal") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t
      type(rmh_saturation_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_t_from_ancillary(f, liq, nl, vap, nv, t, out, detail) &
        bind(c, name="rm_helmholtz_saturation_t_from_ancillary") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      type(c_ptr), value :: liq, vap
      integer(c_size_t), value :: nl, nv
      real(c_double), value :: t
      type(rmh_saturation_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_p_from_ancillary(f, pr, np, liq, nl, vap, nv, t_min, p, out, detail) &
        bind(c, name="rm_helmholtz_saturation_p_from_ancillary") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      type(c_ptr), value :: pr, liq, vap
      integer(c_size_t), value :: np, nl, nv
      real(c_double), value :: t_min, p
      type(rmh_saturation_p_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_vaporization(f, t, rho_l0, rho_v0, out, detail) bind(c, name="rm_helmholtz_vaporization") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, rho_l0, rho_v0
      type(rmh_vaporization_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_saturation_slopes(f, t, liquid0, vapor0, out, detail) &
        bind(c, name="rm_helmholtz_saturation_slopes") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, liquid0, vapor0
      type(rmh_saturation_slopes_values), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_ph(f, p, h, t_lo, t_hi, out, detail) bind(c, name="rm_helmholtz_flash_ph") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, h, t_lo, t_hi
      type(rmh_px_flash), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_ps(f, p, s, t_lo, t_hi, out, detail) bind(c, name="rm_helmholtz_flash_ps") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, s, t_lo, t_hi
      type(rmh_px_flash), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_tq(f, t, quality, rho_l0, vapor_start, out, detail) bind(c, name="rm_helmholtz_flash_tq") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, quality, rho_l0, vapor_start
      type(rmh_quality_flash), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_pq(f, p, quality, t0, rho_l0, vapor_start, out, detail) &
        bind(c, name="rm_helmholtz_flash_pq") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: p, quality, t0, rho_l0, vapor_start
      type(rmh_quality_flash), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_flash_trho(f, t, rho, rho_l0, vapor_start, out, detail) bind(c, name="rm_helmholtz_flash_trho") result(r)
      import
      type(rmh_c_fluid), intent(in) :: f
      real(c_double), value :: t, rho, rho_l0, vapor_start
      type(rmh_density_flash), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface
  interface
    function c_note_text(note) bind(c, name="rm_helmholtz_note_text") result(r)
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: r
    end function
    function c_p_ancillary_pressure(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_pressure_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_ancillary_pressure_dt(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_pressure_dt_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_ancillary_liquid_density(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_liquid_density_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_ancillary_liquid_density_dt(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_liquid_density_dt_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_ancillary_vapor_density(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_vapor_density_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_ancillary_vapor_density_dt(terms, n, t_crit, y_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_ancillary_vapor_density_dt_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit, y_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_surface_tension(terms, n, t_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_surface_tension_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_p_surface_tension_dt(terms, n, t_crit, value, std_dev, correlation, out, out_grad, detail) &
        bind(c, name="rm_helmholtz_surface_tension_dt_propagate") result(r)
      import
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      real(c_double), value :: t_crit
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      type(rmh_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface
  !> Water viscosity, conductivity and ice melting.
  type, bind(c) :: rmh_water_conductivity_critical
    real(c_double) :: cp = 0, cv = 0, viscosity = 0, drho_dp = 0, drho_dp_ref = 0
  end type
  type, bind(c) :: rmh_melting_range_values
    real(c_double) :: lo = 0, hi = 0
  end type
  interface
    function c_water_viscosity(t, rho, out, detail) bind(c, name="rm_helmholtz_water_viscosity") result(r)
      import
      real(c_double), value :: t, rho
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_water_viscosity_enhanced(t, rho, drho_dp, drho_dp_ref, out, detail) bind(c, name="rm_helmholtz_water_viscosity_enhanced") result(r)
      import
      real(c_double), value :: t, rho, drho_dp, drho_dp_ref
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_water_conductivity(t, rho, out, detail) bind(c, name="rm_helmholtz_water_conductivity") result(r)
      import
      real(c_double), value :: t, rho
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_water_conductivity_enhanced(t, rho, critical, out, detail) bind(c, name="rm_helmholtz_water_conductivity_enhanced") result(r)
      import
      real(c_double), value :: t, rho
      type(rmh_water_conductivity_critical), intent(in) :: critical
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_melting_pressure(ice, t, out, detail) bind(c, name="rm_helmholtz_melting_pressure") result(r)
      import
      integer(c_int32_t), value :: ice
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_melting_range(ice, out, detail) bind(c, name="rm_helmholtz_melting_range") result(r)
      import
      integer(c_int32_t), value :: ice
      type(rmh_melting_range_values), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
    function c_sublimation_pressure(t, out, detail) bind(c, name="rm_helmholtz_sublimation_pressure") result(r)
      import
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail

      integer(c_int32_t) :: r
    end function
  end interface
  !> Mixture reducing values.
  type, bind(c) :: rmh_pure_critical
    real(c_double) :: t_c = 0, rho_c = 0
  end type
  type, bind(c) :: rmh_gerg_pair
    real(c_double) :: beta_t = 0, gamma_t = 0, beta_v = 0, gamma_v = 0
  end type
  type, bind(c) :: rmh_lj_pair
    real(c_double) :: zeta_t = 0, zeta_v = 0
  end type
  type, bind(c) :: rmh_reducing
    real(c_double) :: t_r = 0, rho_r = 0
  end type
  type, bind(c) :: rmh_gerg_term
    real(c_double) :: n
    integer(c_int32_t) :: d
    real(c_double) :: t, eta, epsilon, beta, gamma
  end type
  type, bind(c) :: rmh_departure_pair_c
    real(c_double) :: f
    type(c_ptr) :: power
    integer(c_size_t) :: power_len
    type(c_ptr) :: gerg
    integer(c_size_t) :: gerg_len
  end type
  interface
    function c_departure(x, n, pairs, pairs_len, delta, tau, dx, out, detail) bind(c, name="rm_helmholtz_departure") result(r)
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      type(rmh_departure_pair_c), intent(in) :: pairs(*)
      integer(c_size_t), value :: pairs_len
      real(c_double), value :: delta, tau
      real(c_double), intent(inout) :: dx(*)
      type(rmh_derivs), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface
  interface
    function c_reducing_gerg(x, pure, n, pairs, pairs_len, dt_dx, drho_dx, out, detail) bind(c, name="rm_helmholtz_reducing_gerg") result(r)
      import
      real(c_double), intent(in) :: x(*)
      type(rmh_pure_critical), intent(in) :: pure(*)
      integer(c_size_t), value :: n
      type(rmh_gerg_pair), intent(in) :: pairs(*)
      integer(c_size_t), value :: pairs_len
      real(c_double), intent(inout) :: dt_dx(*), drho_dx(*)
      type(rmh_reducing), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
    function c_reducing_lj(x, pure, n, pairs, pairs_len, dt_dx, drho_dx, out, detail) bind(c, name="rm_helmholtz_reducing_lj") result(r)
      import
      real(c_double), intent(in) :: x(*)
      type(rmh_pure_critical), intent(in) :: pure(*)
      integer(c_size_t), value :: n
      type(rmh_lj_pair), intent(in) :: pairs(*)
      integer(c_size_t), value :: pairs_len
      real(c_double), intent(inout) :: dt_dx(*), drho_dx(*)
      type(rmh_reducing), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: r
    end function
  end interface
end module ricemath_helmholtz_c
