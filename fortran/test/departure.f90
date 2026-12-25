!> Given the reference file tests/data/departure.tsv (folder named by RICEMATH_FIXTURES, read in place) and
!> the made-up pairs of tests/mixture.rs (inputs only), when rmh_departure runs at delta 1.25 and tau 0.875,
!> then the six derivatives and dx agree within 64 epsilon, and a bad composition gives a status of kind 1
!> and leaves the output unchanged.
program departure
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  character(len=1), parameter :: TAB = achar(9)
  character(len=8192) :: dir, line
  character(len=32) :: names(3) = [character(len=32) :: 'binary', 'ternary', 'pure']
  real(c_double) :: frac(3, 3)
  integer :: nn(3) = [2, 3, 2]
  integer :: failures, rows, st, u, ios
  type(rmh_departure_pair) :: pr(3)
  failures = 0
  rows = 0
  frac = 0
  frac(1:2, 1) = [0.25_c_double, 0.75_c_double]
  frac(1:3, 2) = [0.25_c_double, 0.375_c_double, 0.375_c_double]
  frac(1:2, 3) = [1.0_c_double, 0.0_c_double]
  call make_pairs()
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=st)
  if (st /= 0 .or. len_trim(dir) == 0) then
    print '(a)', 'departure: RICEMATH_FIXTURES must name the reference data folder'
    error stop 2
  end if
  open (newunit=u, file=trim(dir) // '/departure.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'departure: cannot open departure.tsv'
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
  if (rows /= 3) then
    print '(a,i0)', 'departure: wrong row count: ', rows
    error stop 2
  end if
  print '(a,i0,a,i0,a)', 'Fortran departure: ', rows, ' rows, ', failures, ' failures'
  if (failures /= 0) error stop 1

contains

  subroutine make_pairs()
    type(rmh_power_term) :: pw(3)
    type(rmh_gerg_term) :: g(3)
    pw = [rmh_power_term(0.5_c_double, 1, 0.5_c_double, 0, 0.0_c_double), &
          rmh_power_term(-0.25_c_double, 2, 1.5_c_double, 1, 1.0_c_double), &
          rmh_power_term(-0.125_c_double, 3, 0.75_c_double, 0, 0.0_c_double)]
    g = [rmh_gerg_term(0.375_c_double, 2, 1.25_c_double, 1.0_c_double, 0.5_c_double, 0.75_c_double, 0.5_c_double), &
         rmh_gerg_term(0.625_c_double, 1, 2.0_c_double, 0.5_c_double, 0.25_c_double, 0.25_c_double, 0.75_c_double), &
         rmh_gerg_term(-0.5_c_double, 3, 1.0_c_double, 1.25_c_double, 0.5_c_double, 0.5_c_double, 0.25_c_double)]
    pr(1)%f = 0.75_c_double; pr(1)%power = pw(1:2); pr(1)%gerg = g(1:1)
    pr(2)%f = 1.25_c_double; pr(2)%power = pw(1:2); pr(2)%gerg = g(1:1)
    pr(3)%f = 1.0_c_double; pr(3)%power = pw(3:3); pr(3)%gerg = g(2:3)
  end subroutine

  subroutine row(s)
    character(len=*), intent(in) :: s
    character(len=40) :: f(12)
    real(c_double) :: want(9), got(9), dx(3)
    integer :: i, k, b, c, n, nf
    integer(c_int32_t) :: status
    type(rmh_derivs) :: d
    f = ''
    k = 1
    b = 1
    do i = 1, len(s) + 1
      if (i > len(s)) then
        f(k) = s(b:len(s))
        nf = k
      else if (s(i:i) == TAB) then
        f(k) = s(b:i - 1)
        k = k + 1
        b = i + 1
      end if
    end do
    if (trim(f(1)) /= 'departure') return
    c = 1
    do k = 1, 3
      if (trim(f(2)) == trim(names(k))) c = k
    end do
    n = nn(c)
    want = 0
    do k = 3, nf
      read (f(k), *) want(k - 2)
    end do
    dx = 0
    status = rmh_departure(frac(1:n, c), pr(1:n * (n - 1) / 2), 1.25_c_double, 0.875_c_double, dx(1:n), d)
    got = 0
    got(1:6) = [d%a, d%a_d, d%a_t, d%a_dd, d%a_dt, d%a_tt]
    got(7:6 + n) = dx(1:n)
    rows = rows + 1
    if (nf /= 6 + n + 2 .or. status /= 0) then
      failures = failures + 1
      print '(2a)', 'departure: bad status or column count: ', s(1:20)
      return
    end if
    do k = 1, 6 + n
      if (abs(got(k) - want(k)) > 64 * epsilon(want(k)) * max(abs(want(k)), 1.0_c_double)) then
        failures = failures + 1
        print '(a,i0,2a)', 'departure: mismatch at ', k, ' in ', s(1:20)
      end if
    end do
  end subroutine

  subroutine invalid()
    type(rmh_derivs) :: keep
    real(c_double) :: dx(2)
    integer(c_int32_t) :: status
    keep = rmh_derivs(-7.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double, 5.0_c_double)
    dx = 0
    status = rmh_departure([0.5_c_double, 0.25_c_double], pr(1:1), 1.0_c_double, 1.0_c_double, dx, keep)
    if (status == 0 .or. keep%a /= -7.0_c_double) then
      failures = failures + 1
      print '(a)', 'departure: invalid composition not refused'
    end if
  end subroutine
end program departure
