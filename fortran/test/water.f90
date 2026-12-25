!> Given the reference files tests/data/water_viscosity.tsv, water_conductivity.tsv and water_melting.tsv
!> (folder named by RICEMATH_FIXTURES, read in place), when each row is run through the Fortran module,
!> then the result agrees at the relative tolerance of the row, and an invalid input gives a status
!> of kind 1 and leaves the output unchanged.
program water
  use, intrinsic :: iso_c_binding
  use ricemath_helmholtz
  implicit none
  integer, parameter :: MAXF = 16
  character(len=1), parameter :: TAB = achar(9)
  character(len=4096) :: dir
  integer :: failures, rows, st
  failures = 0
  rows = 0
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=st)
  if (st /= 0 .or. len_trim(dir) == 0) then
    print '(a)', 'water: RICEMATH_FIXTURES must name the reference data folder'
    error stop 2
  end if
  call viscosity_rows(trim(dir) // '/water_viscosity.tsv')
  call conductivity_rows(trim(dir) // '/water_conductivity.tsv')
  call melting_rows(trim(dir) // '/water_melting.tsv')
  call invalid_inputs()
  if (rows < 100) then
    print '(a,i0)', 'water: too few rows: ', rows
    error stop 2
  end if
  print '(a,i0,a,i0,a)', 'Fortran water: ', rows, ' rows, ', failures, ' failures'
  if (failures /= 0) error stop 1

contains

  subroutine open_file(path, unit)
    character(len=*), intent(in) :: path
    integer, intent(out) :: unit
    integer :: ios
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'water: cannot open ', path
      error stop 2
    end if
  end subroutine

  ! Read the next data line; skip comments and the header line.
  subroutine next_line(unit, line, done)
    integer, intent(in) :: unit
    character(len=*), intent(out) :: line
    logical, intent(out) :: done
    integer :: ios
    done = .false.
    do
      read (unit, '(A)', iostat=ios) line
      if (ios /= 0) then
        done = .true.
        return
      end if
      if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:8) == 'function') cycle
      return
    end do
  end subroutine

  ! Split at tabs: field i is line(b(i):e(i)).
  subroutine split(line, b, e, n)
    character(len=*), intent(in) :: line
    integer, intent(out) :: b(MAXF), e(MAXF), n
    integer :: i
    n = 1
    b(1) = 1
    do i = 1, len_trim(line)
      if (line(i:i) == TAB) then
        e(n) = i - 1
        n = n + 1
        b(n) = i + 1
      end if
    end do
    e(n) = len_trim(line)
  end subroutine

  function num(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function

  subroutine check(label, got, want, tol)
    character(len=*), intent(in) :: label
    real(c_double), intent(in) :: got, want, tol
    rows = rows + 1
    if (.not. (abs(got - want) <= tol * abs(want))) then
      failures = failures + 1
      if (failures <= 10) print '(2a,2es24.16)', 'water: ', label, got, want
    end if
  end subroutine

  subroutine viscosity_rows(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    integer :: unit, b(MAXF), e(MAXF), n
    logical :: done
    real(c_double) :: got
    integer(c_int32_t) :: status
    call open_file(path, unit)
    do
      call next_line(unit, line, done)
      if (done) exit
      call split(line, b, e, n)
      if (line(b(1):e(1)) == 'water_viscosity') then
        status = rmh_water_viscosity(num(line(b(2):e(2))), num(line(b(3):e(3))), got)
      else
        status = rmh_water_viscosity_enhanced(num(line(b(2):e(2))), num(line(b(3):e(3))), &
                                              num(line(b(4):e(4))), num(line(b(5):e(5))), got)
      end if
      if (status /= 0) got = -1
      call check('viscosity ' // line(b(1):e(1)), got, num(line(b(6):e(6))), num(line(b(8):e(8))))
    end do
    close (unit)
  end subroutine

  subroutine conductivity_rows(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    integer :: unit, b(MAXF), e(MAXF), n
    logical :: done
    real(c_double) :: got
    type(rmh_water_conductivity_critical) :: c
    integer(c_int32_t) :: status
    call open_file(path, unit)
    do
      call next_line(unit, line, done)
      if (done) exit
      call split(line, b, e, n)
      if (line(b(1):e(1)) == 'water_conductivity') then
        status = rmh_water_conductivity(num(line(b(2):e(2))), num(line(b(3):e(3))), got)
      else
        c = rmh_water_conductivity_critical(num(line(b(4):e(4))), num(line(b(5):e(5))), num(line(b(6):e(6))), &
                                            num(line(b(7):e(7))), num(line(b(8):e(8))))
        status = rmh_water_conductivity_enhanced(num(line(b(2):e(2))), num(line(b(3):e(3))), c, got)
      end if
      if (status /= 0) got = -1
      call check('conductivity ' // line(b(1):e(1)), got, num(line(b(9):e(9))), num(line(b(11):e(11))))
    end do
    close (unit)
  end subroutine

  function ice_code(name) result(code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: code
    select case (name)
    case ('Ih'); code = 0
    case ('III'); code = 1
    case ('V'); code = 2
    case ('VI'); code = 3
    case ('VII'); code = 4
    case default; code = -1
    end select
  end function

  subroutine melting_rows(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    integer :: unit, b(MAXF), e(MAXF), n
    logical :: done
    real(c_double) :: got, sentinel
    type(rmh_melting_range_values) :: range
    integer(c_int32_t) :: status
    character(len=:), allocatable :: fn
    call open_file(path, unit)
    do
      call next_line(unit, line, done)
      if (done) exit
      call split(line, b, e, n)
      fn = line(b(1):e(1))
      sentinel = 12345.0_c_double
      got = sentinel
      if (line(b(4):e(4)) /= '-') then
        ! Given an invalid temperature, then kind 1 and the output is unchanged.
        select case (fn)
        case ('melting_pressure')
          status = rmh_melting_pressure(ice_code(line(b(2):e(2))), num(line(b(3):e(3))), got)
        case default
          status = rmh_sublimation_pressure(num(line(b(3):e(3))), got)
        end select
        rows = rows + 1
        if (iand(status, 255_c_int32_t) /= 1 .or. got /= sentinel) then
          failures = failures + 1
          print '(2a)', 'water: invalid input not rejected: ', trim(line)
        end if
        cycle
      end if
      select case (fn)
      case ('melting_pressure')
        status = rmh_melting_pressure(ice_code(line(b(2):e(2))), num(line(b(3):e(3))), got)
      case ('sublimation_pressure')
        status = rmh_sublimation_pressure(num(line(b(3):e(3))), got)
      case ('melting_range')
        status = rmh_melting_range(ice_code(line(b(2):e(2))), range)
        got = range%lo
        if (num(line(b(3):e(3))) > 0.5_c_double) got = range%hi
      case default
        print '(2a)', 'water: unknown function ', fn
        error stop 2
      end select
      if (status /= 0) got = -1
      call check(fn, got, num(line(b(5):e(5))), max(num(line(b(6):e(6))), 1.0e-15_c_double))
    end do
    close (unit)
  end subroutine

  subroutine invalid_inputs()
    real(c_double) :: out
    integer(c_int32_t) :: status
    type(rmh_water_conductivity_critical) :: c
    type(rmh_melting_range_values) :: range
    out = 7
    status = rmh_water_viscosity(-1.0_c_double, 998.0_c_double, out)
    call expect(status, out == 7, 'water_viscosity negative t')
    status = rmh_water_conductivity(0.0_c_double, 0.0_c_double, out)
    call expect(status, out == 7, 'water_conductivity t = 0')
    c = rmh_water_conductivity_critical(0.0_c_double, 3000.0_c_double, 1.0e-3_c_double, 1.0_c_double, 1.0e-6_c_double)
    status = rmh_water_conductivity_enhanced(298.15_c_double, 998.0_c_double, c, out)
    call expect(status, out == 7, 'water_conductivity_enhanced cp = 0')
    status = rmh_water_viscosity_enhanced(-1.0_c_double, 998.0_c_double, 0.0_c_double, 0.0_c_double, out)
    call expect(status, out == 7, 'water_viscosity_enhanced negative t')
    status = rmh_melting_range(9_c_int32_t, range)
    call expect(status, .true., 'melting_range unknown ice form')
  end subroutine

  subroutine expect(status, unchanged, label)
    integer(c_int32_t), intent(in) :: status
    logical, intent(in) :: unchanged
    character(len=*), intent(in) :: label
    rows = rows + 1
    if (iand(status, 255_c_int32_t) /= 1 .or. .not. unchanged) then
      failures = failures + 1
      print '(2a,i0)', 'water: expected kind 1 for ', label, status
    end if
  end subroutine

end program
