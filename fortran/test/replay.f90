!> Given the result stream of the Rust library (file named by RICEMATH_HELMHOLTZ_RESULTS),
!> when every double precision line is replayed through the Fortran module, then the status kind
!> and every result bit agree. Single precision lines (precision 24) are skipped.
program replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64, iostat_end, iostat_eor
  use ricemath_helmholtz
  implicit none

  integer, parameter :: LINE_MAX = 16384
  character(len=LINE_MAX) :: buf
  character(len=1), parameter :: TAB = achar(9)
  character(len=4096) :: path
  integer :: unit, ios, n, st, rows, differences, end_count, expected_end
  integer :: calls(0:36)
  logical :: have_end
  real(c_double), allocatable :: a(:)
  integer :: pos
  logical :: short

  call get_environment_variable('RICEMATH_HELMHOLTZ_RESULTS', path, status=st)
  if (st /= 0 .or. len_trim(path) == 0) then
    print '(a)', 'replay: RICEMATH_HELMHOLTZ_RESULTS must name the Rust result stream'
    error stop 2
  end if
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(2a)', 'replay: cannot open ', trim(path)
    error stop 2
  end if

  rows = 0
  differences = 0
  end_count = 0
  expected_end = -1
  have_end = .false.
  calls = 0
  do
    read (unit, '(A)', advance='no', size=n, iostat=ios) buf
    if (ios == iostat_end) exit
    if (ios == 0) then
      print '(a)', 'replay: a line is longer than the buffer'
      error stop 2
    end if
    if (ios /= iostat_eor) then
      print '(a)', 'replay: read error'
      error stop 2
    end if
    if (have_end) then
      print '(a)', 'replay: row after END'
      error stop 2
    end if
    if (n >= 4 .and. buf(1:4) == 'END ') then
      read (buf(5:n), *) expected_end
      have_end = .true.
      cycle
    end if
    rows = rows + 1
    call replay_line(buf(1:n))
  end do
  close (unit)

  if (.not. have_end) then
    print '(a)', 'replay: END is missing'
    error stop 2
  end if
  if (rows /= expected_end) then
    print '(a)', 'replay: the row count differs from END'
    error stop 2
  end if
  end_count = sum(calls)
  if (any(calls == 0)) then
    print '(a,*(i0,1x))', 'replay: functions with no double precision row: ', pack([(n, n=0, 36)], calls == 0)
    error stop 2
  end if
  print '(a,i0,a,i0,a)', 'Fortran replay: ', end_count, ' double precision rows, ', differences, ' differences'
  if (differences /= 0) error stop 1

contains

  ! Split a line at tabs, decode and replay it.
  subroutine replay_line(line)
    character(len=*), intent(in) :: line
    integer :: start(9), i, k, k_expected, kind_got
    character(len=:), allocatable :: label
    real(c_double), allocatable :: expected(:), got(:)
    integer(c_int32_t) :: status, status_expected
    integer :: j

    start(1) = 1
    j = 1
    do i = 1, len(line)
      if (line(i:i) == TAB) then
        j = j + 1
        if (j > 8) exit
        start(j) = i + 1
      end if
    end do
    if (j /= 8) then
      print '(2a)', 'replay: invalid line ', line(1:min(60, len(line)))
      error stop 2
    end if
    start(9) = len(line) + 2
    if (line(start(2):start(3) - 2) /= '53') return
    read (line(start(3):start(4) - 2), *) k
    label = line(start(4):start(5) - 2)
    call decode(line(start(5):start(6) - 2), a)
    call decode(line(start(6):start(7) - 2), expected)
    read (line(start(7):start(8) - 2), *) status_expected
    pos = 1
    short = .false.
    calls(k) = calls(k) + 1
    call run(k, status, got)
    k_expected = iand(status_expected, 255)
    kind_got = iand(status, 255)
    if (short) then
      call report(label, k, 'the input list is shorter than the layout')
    else if (kind_got /= k_expected) then
      call report(label, k, 'status kind ' // itoa(kind_got) // ' expected ' // itoa(k_expected))
    else if (status_expected == 0) then
      if (size(got) /= size(expected)) then
        call report(label, k, 'result length ' // itoa(size(got)) // ' expected ' // itoa(size(expected)))
      else if (any(bits(got) /= bits(expected))) then
        call report(label, k, 'result bits differ')
      end if
    end if
  end subroutine

  subroutine report(label, k, text)
    character(len=*), intent(in) :: label, text
    integer, intent(in) :: k
    differences = differences + 1
    if (differences <= 10) print '(a,i0,1x,3a)', 'replay: function ', k, label, ': ', text
  end subroutine

  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: t
    write (t, '(i0)') i
    s = trim(t)
  end function

  elemental function bits(x) result(b)
    real(c_double), intent(in) :: x
    integer(int64) :: b
    b = transfer(x, b)
  end function

  ! Decode hexadecimal words separated by commas; "-" is the empty list.
  subroutine decode(text, values)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: values(:)
    integer :: i, count, first, last
    integer(int64) :: word
    if (text == '-') then
      allocate (values(0))
      return
    end if
    count = 1
    do i = 1, len(text)
      if (text(i:i) == ',') count = count + 1
    end do
    allocate (values(count))
    first = 1
    do i = 1, count
      last = first + 15
      read (text(first:last), '(Z16)') word
      values(i) = transfer(word, values(i))
      first = last + 2
    end do
  end subroutine

  function nxt() result(v)
    real(c_double) :: v
    if (pos > size(a)) then
      short = .true.
      v = 0
    else
      v = a(pos)
    end if
    pos = pos + 1
  end function

  function opt() result(v)
    real(c_double) :: v
    v = 0
    if (pos <= size(a)) v = a(pos)
    pos = pos + 1
  end function

  function count_next() result(c)
    integer :: c
    real(c_double) :: v
    v = nxt()
    c = 0
    if (v >= 0 .and. v < 1.0e6_c_double) c = nint(v)
  end function

  subroutine take_ideal_terms(np, npl, power, planck)
    integer, intent(in) :: np, npl
    type(rmh_ideal_power), allocatable, intent(out) :: power(:)
    type(rmh_planck_einstein), allocatable, intent(out) :: planck(:)
    integer :: i
    allocate (power(np), planck(npl))
    do i = 1, np
      power(i)%n = nxt(); power(i)%t = nxt()
    end do
    do i = 1, npl
      planck(i)%v = nxt(); planck(i)%theta = nxt()
    end do
  end subroutine

  subroutine take_residual_terms(np, ng, na, power, gauss, nonanalytic)
    integer, intent(in) :: np, ng, na
    type(rmh_power_term), allocatable, intent(out) :: power(:)
    type(rmh_gauss_term), allocatable, intent(out) :: gauss(:)
    type(rmh_nonanalytic_term), allocatable, intent(out) :: nonanalytic(:)
    integer :: i
    allocate (power(np), gauss(ng), nonanalytic(na))
    do i = 1, np
      call take_power(power(i))
    end do
    do i = 1, ng
      call take_gauss(gauss(i))
    end do
    do i = 1, na
      call take_nonanalytic(nonanalytic(i))
    end do
  end subroutine

  subroutine take_power(t)
    type(rmh_power_term), intent(out) :: t
    t%n = nxt(); t%d = nint(nxt()); t%t = nxt(); t%l = nint(nxt()); t%gamma = nxt()
  end subroutine

  subroutine take_gauss(t)
    type(rmh_gauss_term), intent(out) :: t
    t%n = nxt(); t%d = nint(nxt()); t%t = nxt(); t%eta = nxt(); t%beta = nxt(); t%gamma = nxt()
    t%epsilon = nxt()
  end subroutine

  subroutine take_nonanalytic(t)
    type(rmh_nonanalytic_term), intent(out) :: t
    t%n = nxt(); t%a = nxt(); t%b = nxt(); t%beta = nxt(); t%big_a = nxt(); t%big_b = nxt()
    t%big_c = nxt(); t%big_d = nxt()
  end subroutine

  subroutine take_double_exp(t)
    type(rmh_double_exp_term), intent(out) :: t
    t%n = nxt(); t%d = nint(nxt()); t%t = nxt(); t%ld = nint(nxt()); t%gd = nxt(); t%lt = nint(nxt())
    t%gt = nxt()
  end subroutine

  subroutine take_ideal(m)
    type(rmh_ideal), intent(out) :: m
    integer :: np, npl
    m%a1 = nxt(); m%a2 = nxt(); m%c = nxt()
    np = count_next(); npl = count_next()
    call take_ideal_terms(np, npl, m%power, m%planck)
  end subroutine

  subroutine take_residual(m)
    type(rmh_residual), intent(out) :: m
    integer :: np, ng, na
    np = count_next(); ng = count_next(); na = count_next()
    call take_residual_terms(np, ng, na, m%power, m%gauss, m%nonanalytic)
  end subroutine

  subroutine take_fluid(f)
    type(rmh_fluid), intent(out) :: f
    integer :: np, npl, ncp, ncg, nca
    f%t_red = nxt(); f%rho_red = nxt(); f%r = nxt(); f%molar_mass = nxt()
    f%t_crit = nxt(); f%p_crit = nxt(); f%rho_crit = nxt(); f%rho_max = nxt()
    f%a1 = nxt(); f%a2 = nxt(); f%c = nxt()
    np = count_next(); npl = count_next()
    call take_ideal_terms(np, npl, f%ideal_power, f%planck)
    ncp = count_next(); ncg = count_next(); nca = count_next()
    call take_residual_terms(ncp, ncg, nca, f%power, f%gauss, f%nonanalytic)
  end subroutine

  subroutine take_ancillary(terms, count)
    type(rmh_ancillary_term), allocatable, intent(out) :: terms(:)
    integer, intent(in) :: count
    integer :: i
    allocate (terms(count))
    do i = 1, count
      terms(i)%n = nxt(); terms(i)%t = nxt()
    end do
  end subroutine

  subroutine derivs_flat(d, got)
    type(rmh_derivs), intent(in) :: d
    real(c_double), allocatable, intent(out) :: got(:)
    got = [d%a, d%a_d, d%a_t, d%a_dd, d%a_dt, d%a_tt]
  end subroutine

  function state_flat(s) result(v)
    type(rmh_state_values), intent(in) :: s
    real(c_double) :: v(13)
    v = [s%p, s%z, s%u, s%h, s%s, s%a, s%g, s%cv, s%cp, s%w, s%dp_drho, s%dp_dt, s%ln_phi]
  end function

  function sat_flat(s) result(v)
    type(rmh_saturation_values), intent(in) :: s
    real(c_double) :: v(4)
    v = [s%p, s%rho_l, s%rho_v, real(s%iterations, c_double)]
  end function

  function qflash_flat(q) result(v)
    type(rmh_quality_flash), intent(in) :: q
    real(c_double) :: v(8)
    v = [q%t, q%p, q%rho_l, q%rho_v, q%rho, q%u, q%h, q%s]
  end function

  function vap_flat(w) result(v)
    type(rmh_vaporization_values), intent(in) :: w
    real(c_double) :: v(7)
    v = [sat_flat(w%sat), w%dh, w%ds, w%dp_dt]
  end function

  ! Build the inputs of function k from the flat list, call it and flatten its result.
  subroutine run(k, status, got)
    integer, intent(in) :: k
    integer(c_int32_t), intent(out) :: status
    real(c_double), allocatable, intent(out) :: got(:)
    type(rmh_fluid) :: f
    type(rmh_ideal) :: mi
    type(rmh_residual) :: mr
    type(rmh_derivs) :: d
    type(rmh_power_term), allocatable :: pt(:)
    type(rmh_gauss_term), allocatable :: gt(:)
    type(rmh_nonanalytic_term), allocatable :: nt(:)
    type(rmh_double_exp_term), allocatable :: et(:)
    type(rmh_ancillary_term), allocatable :: at(:), bt(:), ct(:)
    type(rmh_planck_einstein), allocatable :: sh(:), ch(:)
    type(rmh_state_values) :: sv
    type(rmh_state_derived_values) :: dv
    type(rmh_flash_values) :: fv
    type(rmh_saturation_values) :: sat
    type(rmh_saturation_p_values) :: satp
    type(rmh_vaporization_values) :: vap
    type(rmh_saturation_slopes_values) :: slopes
    type(rmh_px_flash) :: px
    type(rmh_quality_flash) :: qf
    type(rmh_density_flash) :: df
    type(rmh_spinodal) :: spin
    real(c_double) :: x, s1, s2, s3, s4, s5
    integer :: nterms, i, nh, width

    status = 0
    allocate (got(0))
    select case (k)
    case (0)
      call take_ideal(mi); s1 = nxt(); s2 = nxt()
      status = rmh_alpha0(mi, s1, s2, d)
      if (status == 0) call derivs_flat(d, got)
    case (1)
      call take_residual(mr); s1 = nxt(); s2 = nxt()
      status = rmh_alphar(mr, s1, s2, d)
      if (status == 0) call derivs_flat(d, got)
    case (2, 3, 4, 22)
      s1 = nxt(); s2 = nxt()
      select case (k)
      case (2)
        nterms = (size(a) - 2) / 5
        allocate (pt(nterms)); do i = 1, nterms; call take_power(pt(i)); end do
        status = rmh_power_terms(pt, s1, s2, d)
      case (3)
        nterms = (size(a) - 2) / 7
        allocate (gt(nterms)); do i = 1, nterms; call take_gauss(gt(i)); end do
        status = rmh_gauss_terms(gt, s1, s2, d)
      case (4)
        nterms = (size(a) - 2) / 8
        allocate (nt(nterms)); do i = 1, nterms; call take_nonanalytic(nt(i)); end do
        status = rmh_nonanalytic_terms(nt, s1, s2, d)
      case default
        nterms = (size(a) - 2) / 7
        allocate (et(nterms)); do i = 1, nterms; call take_double_exp(et(i)); end do
        status = rmh_double_exp_terms(et, s1, s2, d)
      end select
      if (status == 0) call derivs_flat(d, got)
    case (5, 6, 7, 18, 19, 20, 16, 17, 24)
      width = 3
      if (k == 16 .or. k == 17) width = 2
      if (k == 24) width = 4
      s1 = nxt(); s2 = nxt(); s3 = 0; s4 = 0
      if (width >= 3) s3 = nxt()
      if (width >= 4) s4 = nxt()
      call take_ancillary(at, (size(a) - width) / 2)
      select case (k)
      case (5); status = rmh_ancillary_pressure(at, s1, s2, s3, x)
      case (6); status = rmh_ancillary_liquid_density(at, s1, s2, s3, x)
      case (7); status = rmh_ancillary_vapor_density(at, s1, s2, s3, x)
      case (18); status = rmh_ancillary_pressure_dt(at, s1, s2, s3, x)
      case (19); status = rmh_ancillary_liquid_density_dt(at, s1, s2, s3, x)
      case (20); status = rmh_ancillary_vapor_density_dt(at, s1, s2, s3, x)
      case (16); status = rmh_surface_tension(at, s1, s2, x)
      case (17); status = rmh_surface_tension_dt(at, s1, s2, x)
      case default; status = rmh_ancillary_temperature(at, s1, s2, s3, s4, x)
      end select
      if (status == 0) got = [x]
    case (21)
      s1 = nxt(); nh = count_next()
      allocate (sh(nh)); do i = 1, nh; sh(i)%v = nxt(); sh(i)%theta = nxt(); end do
      nh = (size(a) - pos + 1) / 2
      allocate (ch(max(nh, 0))); do i = 1, nh; ch(i)%v = nxt(); ch(i)%theta = nxt(); end do
      status = rmh_sinh_cosh_terms(sh, ch, s1, d)
      if (status == 0) call derivs_flat(d, got)
    case (25)
      call take_fluid(f); s1 = nxt(); s2 = nxt()
      nterms = count_next()
      call take_ancillary(at, nterms)
      nh = count_next()
      call take_ancillary(bt, nh)
      call take_ancillary(ct, (size(a) - pos + 1) / 2)
      status = rmh_saturation_p_from_ancillary(f, at, bt, ct, s1, s2, satp)
      if (status == 0) got = [satp%t, satp%rho_l, satp%rho_v, real(satp%iterations, c_double)]
    case default
      call take_fluid(f)
      s1 = opt(); s2 = opt(); s3 = opt(); s4 = opt(); s5 = opt()
      ! Fixed positions: the functions read the leading scalars they need.
      select case (k)
      case (8)
        status = rmh_state(f, s1, s2, sv)
        if (status == 0) got = state_flat(sv)
      case (9)
        status = rmh_density_pt(f, s1, s2, nint(s3, c_int32_t), x)
        if (status == 0) got = [x]
      case (10)
        status = rmh_flash_pt(f, s1, s2, fv)
        if (status == 0) got = [real(fv%phase, c_double), fv%rho, state_flat(fv%state)]
      case (11)
        status = rmh_saturation_t(f, s1, s2, s3, sat)
        if (status == 0) got = sat_flat(sat)
      case (12)
        status = rmh_saturation_p(f, s1, s2, s3, s4, satp)
        if (status == 0) got = [satp%t, satp%rho_l, satp%rho_v, real(satp%iterations, c_double)]
      case (13)
        status = rmh_virial_b(f, s1, x)
        if (status == 0) got = [x]
      case (14)
        status = rmh_virial_c(f, s1, x)
        if (status == 0) got = [x]
      case (15)
        status = rmh_boyle_temperature(f, s1, s2, x)
        if (status == 0) got = [x]
      case (23)
        status = rmh_spinodal_densities(f, s1, spin)
        if (status == 0) got = [spin%rho_v, spin%rho_l]
      case (26)
        status = rmh_state_derived(f, s1, s2, dv)
        if (status == 0) got = [dv%kappa_t, dv%alpha_p, dv%mu_jt, dv%kappa_s, dv%gamma, dv%kappa_isentropic]
      case (27)
        status = rmh_vaporization(f, s1, s2, s3, vap)
        if (status == 0) got = vap_flat(vap)
      case (28)
        status = rmh_saturation_slopes(f, s1, s2, s3, slopes)
        if (status == 0) then
          got = [vap_flat(slopes%vap), slopes%drho_l_dt, slopes%drho_v_dt, slopes%dh_l_dt, slopes%dh_v_dt, &
                 slopes%c_sat_l, slopes%c_sat_v]
        end if
      case (29)
        status = rmh_flash_ph(f, s1, s2, s3, s4, px)
        if (status == 0) got = [px%t, px%rho, px%quality]
      case (30)
        status = rmh_flash_ps(f, s1, s2, s3, s4, px)
        if (status == 0) got = [px%t, px%rho, px%quality]
      case (31)
        status = rmh_flash_tq(f, s1, s2, s3, s4, qf)
        if (status == 0) got = qflash_flat(qf)
      case (32)
        status = rmh_flash_pq(f, s1, s2, s3, s4, s5, qf)
        if (status == 0) got = qflash_flat(qf)
      case (33)
        status = rmh_flash_trho(f, s1, s2, s3, s4, df)
        if (status == 0) then
          if (df%phase == 0) then
            got = [real(df%phase, c_double), state_flat(df%state)]
          else
            got = [real(df%phase, c_double), df%quality, qflash_flat(df%flash)]
          end if
        end if
      case (34)
        status = rmh_virial_b_dt(f, s1, x)
        if (status == 0) got = [x]
      case (35)
        status = rmh_joule_thomson_zero_density(f, s1, x)
        if (status == 0) got = [x]
      case (36)
        status = rmh_joule_thomson_inversion_zero_density(f, s1, s2, x)
        if (status == 0) got = [x]
      case default
        error stop 'replay: unknown function number'
      end select
    end select
  end subroutine

end program replay
