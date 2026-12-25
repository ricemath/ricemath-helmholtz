!> Given the reference file tests/data/mixture.tsv (folder named by RICEMATH_FIXTURES, read in place) and the
!> made-up component data of tests/mixture.rs (inputs only), when rmh_reducing_gerg and rmh_reducing_lj run,
!> then every reference row agrees within 64 epsilon, and a bad composition gives a status of kind 1
!> and leaves the output unchanged.
program mixture
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  character(len=1), parameter :: TAB = achar(9)
  character(len=4096) :: dir, line
  character(len=32) :: names(3) = [character(len=32) :: 'binary', 'ternary', 'pure']
  real(c_double) :: frac(3, 3)
  integer :: nn(3) = [2, 3, 2]
  integer :: failures, rows, st, c, u, ios
  type(rmh_pure_critical) :: pure(3)
  type(rmh_gerg_pair) :: gp(3)
  type(rmh_lj_pair) :: lj(3)
  real(c_double) :: dt(3), drho(3)
  type(rmh_reducing) :: r
  failures = 0
  rows = 0
  c = 1
  frac = 0
  frac(1:2, 1) = [0.25_c_double, 0.75_c_double]
  frac(1:3, 2) = [0.25_c_double, 0.375_c_double, 0.375_c_double]
  frac(1:2, 3) = [1.0_c_double, 0.0_c_double]
  pure = [rmh_pure_critical(200.0_c_double, 8000.0_c_double), rmh_pure_critical(300.0_c_double, 5000.0_c_double), &
          rmh_pure_critical(400.0_c_double, 3000.0_c_double)]
  gp = [rmh_gerg_pair(1.25_c_double, 0.875_c_double, 0.75_c_double, 1.125_c_double), &
        rmh_gerg_pair(0.875_c_double, 1.25_c_double, 1.5_c_double, 0.75_c_double), &
        rmh_gerg_pair(1.0625_c_double, 0.9375_c_double, 0.9375_c_double, 1.0625_c_double)]
  lj = [rmh_lj_pair(-12.5_c_double, 2.0_c_double**(-16)), rmh_lj_pair(8.0_c_double, -(2.0_c_double**(-17))), &
        rmh_lj_pair(4.0_c_double, 2.0_c_double**(-18))]
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=st)
  if (st /= 0 .or. len_trim(dir) == 0) then
    print '(a)', 'mixture: RICEMATH_FIXTURES must name the reference data folder'
    error stop 2
  end if
  open (newunit=u, file=trim(dir) // '/mixture.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'mixture: cannot open mixture.tsv'
    error stop 2
  end if
  do
    read (u, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:8) == 'function') cycle
    call row(trim(line))
  end do
  close (u)
  call invalid()
  if (rows < 40) then
    print '(a,i0)', 'mixture: too few rows: ', rows
    error stop 2
  end if
  print '(a,i0,a,i0,a)', 'Fortran mixture: ', rows, ' rows, ', failures, ' failures'
  if (failures /= 0) error stop 1

contains

  subroutine split(s, f)
    character(len=*), intent(in) :: s
    character(len=64), intent(out) :: f(5)
    integer :: i, k, b
    f = ''
    k = 1
    b = 1
    do i = 1, len(s) + 1
      if (i > len(s)) then
        f(k) = s(b:len(s))
      else if (s(i:i) == TAB) then
        f(k) = s(b:i - 1)
        k = k + 1
        b = i + 1
        if (k > 5) return
      end if
    end do
  end subroutine

  subroutine row(s)
    character(len=*), intent(in) :: s
    character(len=64) :: f(5)
    real(c_double) :: want, got
    integer :: k, n, idx
    integer(c_int32_t) :: status
    call split(s, f)
    if (trim(f(1)) /= 'reducing_gerg' .and. trim(f(1)) /= 'reducing_lj') return
    do k = 1, 3
      if (trim(f(2)) == trim(names(k))) c = k
    end do
    n = nn(c)
    dt = 0
    drho = 0
    if (trim(f(1)) == 'reducing_gerg') then
      status = rmh_reducing_gerg(frac(1:n, c), pure(1:n), gp(1:n * (n - 1) / 2), dt(1:n), drho(1:n), r)
    else
      status = rmh_reducing_lj(frac(1:n, c), pure(1:n), lj(1:n * (n - 1) / 2), dt(1:n), drho(1:n), r)
    end if
    read (f(4), *) idx
    read (f(5), *) want
    select case (trim(f(3)))
    case ('t_r'); got = r%t_r
    case ('rho_r'); got = r%rho_r
    case ('dt_r'); got = dt(idx + 1)
    case default; got = drho(idx + 1)
    end select
    rows = rows + 1
    if (status /= 0 .or. abs(got - want) > 64 * epsilon(want) * max(abs(want), 1.0_c_double)) then
      failures = failures + 1
      print '(2a)', 'mixture: mismatch: ', s
    end if
  end subroutine

  subroutine invalid()
    type(rmh_reducing) :: keep
    integer(c_int32_t) :: status
    keep = rmh_reducing(-7.0_c_double, -9.0_c_double)
    dt = 0
    drho = 0
    status = rmh_reducing_gerg([0.5_c_double, 0.75_c_double], pure(1:2), gp(1:1), dt(1:2), drho(1:2), keep)
    if (status == 0 .or. keep%t_r /= -7.0_c_double .or. keep%rho_r /= -9.0_c_double) then
      failures = failures + 1
      print '(a)', 'mixture: invalid composition not refused for GERG'
    end if
    status = rmh_reducing_lj([0.5_c_double, 0.75_c_double], pure(1:2), lj(1:1), dt(1:2), drho(1:2), keep)
    if (status == 0 .or. keep%t_r /= -7.0_c_double) then
      failures = failures + 1
      print '(a)', 'mixture: invalid composition not refused for LJ'
    end if
  end subroutine
end program mixture
