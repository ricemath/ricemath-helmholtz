package Math::RiceMath::Helmholtz;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Helmholtz::FFI ();
use File::Basename                 qw(dirname);
use File::Spec                     ();
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my $module_dir = File::Spec->rel2abs( dirname(__FILE__) );

sub library_names {
    my ($os) = @_;
    return qw(ricemath_helmholtz_capi.dll libricemath_helmholtz_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_helmholtz_capi.dylib')                           if $os eq 'darwin';
    return ('libricemath_helmholtz_capi.so');
}

sub first_library {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub alien_library {
    my @paths = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs; };
    return ( grep { defined $_ && -f $_ } @paths )[0];
}

sub checked_library {
    my $path = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_helmholtz_capi' );
    };
    return $path if defined $path && -f $path;
    return;
}

sub library_path {
    my $override = $ENV{RICEMATH_HELMHOLTZ_LIB};
    return $override if defined $override && length $override && -f $override;
    my @names = library_names($^O);
    my $root  = $module_dir;
    $root = dirname($root) for 1 .. 4;
    my $fallback = File::Spec->catdir( $root, 'target', 'release' );
    if ( !defined $override || !length $override ) {
        my $path = alien_library();
        return $path if defined $path;
        $path = first_library( \@names,
            map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Helmholtz' ) }
            grep { !ref $_ } @INC );
        return $path if defined $path;
        $path = checked_library();
        return $path if defined $path;
        my $variable
            = $^O eq 'MSWin32' ? 'PATH'
            : $^O eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
            :                    'LD_LIBRARY_PATH';
        my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
        $path = first_library( \@names, split( $separator, $ENV{$variable} // q{} ),
            '/usr/local/lib', '/usr/lib', '/opt/homebrew/lib', $fallback );
        return $path if defined $path;
    }
    Math::RiceMath::Helmholtz::Error::LibraryNotFound->throw(
              message => 'C library missing: RICEMATH_HELMHOLTZ_LIB='
            . ( $override // '(unset)' )
            . '; expected='
            . join( q{,}, @names )
            . "; fallback=$fallback; get a C archive from "
            . 'https://github.com/ricemath/ricemath-helmholtz/releases' );
    return;
}

my @table = (
    [qw(ancillary_pressure scalar terms:ancillary[] t_crit:real p_crit:real t:real)],
    [qw(ancillary_liquid_density scalar terms:ancillary[] t_crit:real rho_crit:real t:real)],
    [qw(ancillary_vapor_density scalar terms:ancillary[] t_crit:real rho_crit:real t:real)],
    [qw(surface_tension scalar terms:ancillary[] t_crit:real t:real)],
    [qw(surface_tension_dt scalar terms:ancillary[] t_crit:real t:real)],
    [qw(ancillary_pressure_dt scalar terms:ancillary[] t_crit:real p_crit:real t:real)],
    [qw(ancillary_liquid_density_dt scalar terms:ancillary[] t_crit:real rho_crit:real t:real)],
    [qw(ancillary_vapor_density_dt scalar terms:ancillary[] t_crit:real rho_crit:real t:real)],
    [qw(alpha0 derivs ideal:ideal delta:real tau:real)],
    [qw(sinh_cosh_terms derivs sinh:planck[] cosh:planck[] tau:real)],
    [qw(power_terms derivs terms:power[] delta:real tau:real)],
    [qw(gauss_terms derivs terms:gauss[] delta:real tau:real)],
    [qw(nonanalytic_terms derivs terms:nonanalytic[] delta:real tau:real)],
    [qw(alphar derivs res:residual delta:real tau:real)],
    [qw(double_exp_terms derivs terms:double_exp[] delta:real tau:real)],
    [qw(density_pt scalar fluid:fluid p:real t:real phase:sint32)],
    [qw(spinodal_densities spinodal fluid:fluid t:real)],
    [qw(saturation_p saturation fluid:fluid p:real t0:real rho_l0:real vapor_start:real)],
    [qw(ancillary_temperature scalar terms:ancillary[] t_crit:real p_crit:real t_min:real p:real)],
    [   qw(saturation_p_from_ancillary saturation fluid:fluid pressure:ancillary[] liquid:ancillary[] vapor:ancillary[] t_min:real p:real)
    ],
    [qw(state_derived state_derived fluid:fluid t:real rho:real)],
    [qw(state state fluid:fluid t:real rho:real)],
    [qw(vaporization vaporization fluid:fluid t:real rho_l0:real rho_v0:real)],
    [qw(saturation_slopes saturation_slopes fluid:fluid t:real liquid0:real vapor0:real)],
    [qw(saturation_t saturation_t fluid:fluid t:real rho_l0:real vapor_start:real)],
    [qw(flash_pt flash fluid:fluid p:real t:real)],
    [qw(flash_ph px_flash fluid:fluid p:real h:real t_lo:real t_hi:real)],
    [qw(flash_ps px_flash fluid:fluid p:real s:real t_lo:real t_hi:real)],
    [qw(flash_tq quality_flash fluid:fluid t:real quality:real rho_l0:real vapor_start:real)],
    [   qw(flash_pq quality_flash fluid:fluid p:real quality:real t0:real rho_l0:real vapor_start:real)
    ],
    [qw(flash_trho density_flash fluid:fluid t:real rho:real rho_l0:real vapor_start:real)],
    [qw(virial_b scalar fluid:fluid t:real)],
    [qw(virial_c scalar fluid:fluid t:real)],
    [qw(boyle_temperature scalar fluid:fluid t_lo:real t_hi:real)],
    [qw(virial_b_dt scalar fluid:fluid t:real)],
    [qw(joule_thomson_zero_density scalar fluid:fluid t:real)],
    [qw(joule_thomson_inversion_zero_density scalar fluid:fluid t_lo:real t_hi:real)],
);

for my $row (@table) {
    for my $precision (qw(double float)) {
        my $name = $row->[0] . ( $precision eq 'float' ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed public function table.
        no strict 'refs';
        *{$name} = sub { return Math::RiceMath::Helmholtz::FFI::call( $row, $precision, @_ ); };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Helmholtz - Helmholtz energy equations of state, calculated by a verified Rust core

=head1 VERSION

Version v0.1.1

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Helmholtz qw(alpha0 state density_pt);

    # Synthetic ideal gas: these constants do not describe a real fluid.
    my $ideal = { a1 => 0, a2 => 0, c => 2.5, power => [], planck => [] };
    my $fluid = {
        t_red => 300, rho_red => 1000, r => 8.314, molar_mass => 0.028,
        t_crit => 300, p_crit => 1e6, rho_crit => 1000, rho_max => 5000,
        ideal    => $ideal,
        residual => { power => [], gauss => [], nonanalytic => [] },
    };
    my $energy = alpha0( $ideal, 1, 1 );
    printf "Reduced ideal energy: %.3f\n", $energy->{a};
    my $point = state( $fluid, 300, 1 );
    printf "Pressure: %.3f Pa\n", $point->{p};
    printf "Vapor density: %.3f mol/m^3\n", density_pt( $fluid, $point->{p}, 300, 1 );

=head1 DESCRIPTION

This module calculates Helmholtz energy equations of state. It gives state
properties, saturation, flashes, virial coefficients and ancillary equations.
All quantities use molar SI units.

The module has no second implementation of the maths. It calls the verified
Rust core through the C<ricemath-helmholtz-capi> C shared library. It uses
L<FFI::Platypus> to do this. Get prebuilt binaries from
L<https://github.com/ricemath/ricemath-helmholtz/releases>. Or set
C<RICEMATH_HELMHOLTZ_LIB> to the path of the shared library file.

Release 0.1 ships no real-fluid coefficient data. Fluid coefficients are
caller inputs. Each function also has a C<_f32> twin with the same arguments.

Without an override, the loader checks optional C<Alien::RiceMath>, installed
share directories, optional C<FFI::CheckLib>, system library paths, and the
C<target/release/> folder of a checkout. The library loads on the first call.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.

=head1 INSTALLATION

First, install the prebuilt C<ricemath-helmholtz-capi> shared library from
L<https://github.com/ricemath/ricemath-helmholtz/releases>. Or set
C<RICEMATH_HELMHOLTZ_LIB> to the absolute path of the library file.

Then install the module:

    cpanm Math::RiceMath::Helmholtz

This needs Perl 5.20 or later and C<FFI::Platypus> 2.00 or later.

=head1 EXPORTS

Nothing is exported by default. Name each function in the C<use> line. These
names are in C<@EXPORT_OK>:

    use Math::RiceMath::Helmholtz qw(state flash_pt virial_b);

Each function below also has a C<_f32> twin in C<@EXPORT_OK>.

=head1 FUNCTIONS

Arguments follow the order in the call form. Terms come first, then scalar
arguments. Terms are arrayrefs of hashrefs. Fluid, ideal and residual inputs are
hashrefs. A fluid has the fields C<t_red, rho_red, r, molar_mass, t_crit,
p_crit, rho_crit, rho_max, ideal, residual>. Every field is required, but
array lengths are calculated. Empty arrays are allowed.

=head2 ancillary_pressure

Saturation pressure in Pa from an ancillary equation at temperature C<t>.

    my $result = ancillary_pressure($terms, $t_crit, $p_crit, $t);

Inputs: C<terms, t_crit, p_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_pressure_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_liquid_density

Saturated liquid density in mol/m^3 from an ancillary equation.

    my $result = ancillary_liquid_density($terms, $t_crit, $rho_crit, $t);

Inputs: C<terms, t_crit, rho_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_liquid_density_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_vapor_density

Saturated vapor density in mol/m^3 from an ancillary equation.

    my $result = ancillary_vapor_density($terms, $t_crit, $rho_crit, $t);

Inputs: C<terms, t_crit, rho_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_vapor_density_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 surface_tension

Surface tension in N/m from a surface tension term list.

    my $result = surface_tension($terms, $t_crit, $t);

Inputs: C<terms, t_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<surface_tension_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 surface_tension_dt

Derivative of surface tension with respect to temperature (N/(m K)).

    my $result = surface_tension_dt($terms, $t_crit, $t);

Inputs: C<terms, t_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<surface_tension_dt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_pressure_dt

Derivative of the ancillary pressure with respect to temperature (Pa/K).

    my $result = ancillary_pressure_dt($terms, $t_crit, $p_crit, $t);

Inputs: C<terms, t_crit, p_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_pressure_dt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_liquid_density_dt

Derivative of the ancillary liquid density with respect to temperature.

    my $result = ancillary_liquid_density_dt($terms, $t_crit, $rho_crit, $t);

Inputs: C<terms, t_crit, rho_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_liquid_density_dt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_vapor_density_dt

Derivative of the ancillary vapor density with respect to temperature.

    my $result = ancillary_vapor_density_dt($terms, $t_crit, $rho_crit, $t);

Inputs: C<terms, t_crit, rho_crit, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_vapor_density_dt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 alpha0

Reduced ideal-gas Helmholtz energy and its partial derivatives.

    my $result = alpha0($ideal, $delta, $tau);

Inputs: C<ideal, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<alpha0_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 sinh_cosh_terms

Sum of the Planck-Einstein sinh and cosh ideal terms and their derivatives.

    my $result = sinh_cosh_terms($sinh, $cosh, $tau);

Inputs: C<sinh, cosh, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<sinh_cosh_terms_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 power_terms

Sum of the power terms of the residual energy and its derivatives.

    my $result = power_terms($terms, $delta, $tau);

Inputs: C<terms, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<power_terms_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 gauss_terms

Sum of the Gaussian terms of the residual energy and its derivatives.

    my $result = gauss_terms($terms, $delta, $tau);

Inputs: C<terms, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<gauss_terms_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 nonanalytic_terms

Sum of the nonanalytic terms of the residual energy and its derivatives.

    my $result = nonanalytic_terms($terms, $delta, $tau);

Inputs: C<terms, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<nonanalytic_terms_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 alphar

Reduced residual Helmholtz energy and its partial derivatives.

    my $result = alphar($res, $delta, $tau);

Inputs: C<res, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<alphar_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 double_exp_terms

Sum of the double exponential terms of the residual energy and its derivatives.

    my $result = double_exp_terms($terms, $delta, $tau);

Inputs: C<terms, delta, tau>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<a, a_d, a_t, a_dd, a_dt, a_tt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<double_exp_terms_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 density_pt

Density in mol/m^3 at a given pressure and temperature. Argument C<phase> is 0 for liquid (largest stable root), 1 for vapor (smallest), or 2 for stable (least Gibbs energy, vapor on a tie).

    my $result = density_pt($fluid, $p, $t, $phase);

Inputs: C<fluid, p, t, phase>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<density_pt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 spinodal_densities

Vapor and liquid spinodal densities at a temperature.

    my $result = spinodal_densities($fluid, $t);

Inputs: C<fluid, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<rho_v, rho_l>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<spinodal_densities_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 saturation_p

Saturation state found from a pressure, with start values for the solver.

    my $result = saturation_p($fluid, $p, $t0, $rho_l0, $vapor_start);

Inputs: C<fluid, p, t0, rho_l0, vapor_start>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, rho_l, rho_v, iterations>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<saturation_p_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 ancillary_temperature

Temperature in K at a pressure, by inverting the ancillary pressure equation.

    my $result = ancillary_temperature($terms, $t_crit, $p_crit, $t_min, $p);

Inputs: C<terms, t_crit, p_crit, t_min, p>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<ancillary_temperature_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 saturation_p_from_ancillary

Saturation state at a pressure, started from ancillary equations.

    my $result = saturation_p_from_ancillary($fluid, $pressure, $liquid, $vapor, $t_min, $p);

Inputs: C<fluid, pressure, liquid, vapor, t_min, p>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, rho_l, rho_v, iterations>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<saturation_p_from_ancillary_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 state_derived

Derived response quantities (compressibility, expansivity, Joule-Thomson and related) at T and rho.

    my $result = state_derived($fluid, $t, $rho);

Inputs: C<fluid, t, rho>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<state_derived_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 state

Thermodynamic state (pressure, energies, heat capacities, speed of sound and more) at temperature and density.

    my $result = state($fluid, $t, $rho);

Inputs: C<fluid, t, rho>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<state_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 vaporization

Saturation state at a temperature, plus enthalpy and entropy of vaporization.

    my $result = vaporization($fluid, $t, $rho_l0, $rho_v0);

Inputs: C<fluid, t, rho_l0, rho_v0>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with saturation keys prefixed C<sat_>, plus C<dh, ds, dp_dt>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<vaporization_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 saturation_slopes

Vaporization result plus the slopes of the saturation curves.

    my $result = saturation_slopes($fluid, $t, $liquid0, $vapor0);

Inputs: C<fluid, t, liquid0, vapor0>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with vaporization keys prefixed C<vap_>, plus C<drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<saturation_slopes_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 saturation_t

Saturation state found from a temperature, with start values for the solver.

    my $result = saturation_t($fluid, $t, $rho_l0, $vapor_start);

Inputs: C<fluid, t, rho_l0, vapor_start>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<p, rho_l, rho_v, iterations>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<saturation_t_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_pt

Pressure-temperature flash: phase, density and state.

    my $result = flash_pt($fluid, $p, $t);

Inputs: C<fluid, p, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<phase, rho> and state keys prefixed C<state_>. Phase 0 is liquid, 1 vapor, 2 supercritical.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_pt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_ph

Pressure-enthalpy flash inside a temperature bracket.

    my $result = flash_ph($fluid, $p, $h, $t_lo, $t_hi);

Inputs: C<fluid, p, h, t_lo, t_hi>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, rho, quality>. Quality is NaN for a single phase.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_ph_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_ps

Pressure-entropy flash inside a temperature bracket.

    my $result = flash_ps($fluid, $p, $s, $t_lo, $t_hi);

Inputs: C<fluid, p, s, t_lo, t_hi>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, rho, quality>. Quality is NaN for a single phase.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_ps_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_tq

Temperature-quality flash.

    my $result = flash_tq($fluid, $t, $quality, $rho_l0, $vapor_start);

Inputs: C<fluid, t, quality, rho_l0, vapor_start>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, p, rho_l, rho_v, rho, u, h, s>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_tq_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_pq

Pressure-quality flash.

    my $result = flash_pq($fluid, $p, $quality, $t0, $rho_l0, $vapor_start);

Inputs: C<fluid, p, quality, t0, rho_l0, vapor_start>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<t, p, rho_l, rho_v, rho, u, h, s>.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_pq_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 flash_trho

Temperature-density flash: phase, quality and state.

    my $result = flash_trho($fluid, $t, $rho, $rho_l0, $vapor_start);

Inputs: C<fluid, t, rho, rho_l0, vapor_start>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A hashref with C<phase, quality>, state keys prefixed C<state_>, and quality flash keys prefixed C<flash_>. Phase 0 is a single state, 1 is two phases. Inactive fields are zero.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<flash_trho_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 virial_b

Second virial coefficient in m^3/mol.

    my $result = virial_b($fluid, $t);

Inputs: C<fluid, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<virial_b_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 virial_c

Third virial coefficient in m^6/mol^2.

    my $result = virial_c($fluid, $t);

Inputs: C<fluid, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<virial_c_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 boyle_temperature

Boyle temperature in K, searched in the bracket C<t_lo> to C<t_hi>.

    my $result = boyle_temperature($fluid, $t_lo, $t_hi);

Inputs: C<fluid, t_lo, t_hi>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<boyle_temperature_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 virial_b_dt

Derivative of the second virial coefficient with respect to K.

    my $result = virial_b_dt($fluid, $t);

Inputs: C<fluid, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<virial_b_dt_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 joule_thomson_zero_density

Zero-density Joule-Thomson coefficient in K/Pa.

    my $result = joule_thomson_zero_density($fluid, $t);

Inputs: C<fluid, t>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<joule_thomson_zero_density_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head2 joule_thomson_inversion_zero_density

Zero-density Joule-Thomson inversion temperature in K, searched in a bracket.

    my $result = joule_thomson_inversion_zero_density($fluid, $t_lo, $t_hi);

Inputs: C<fluid, t_lo, t_hi>. All quantities use molar SI units (K, Pa, mol/m^3, J/mol). Hashref and arrayref inputs must hold every field named in the C header. Equation validity is the duty of the caller.

Returns: A plain number.

Throws: a L<Math::RiceMath::Helmholtz::Error> subclass when the C library reports a failure.

Twin: C<joule_thomson_inversion_zero_density_f32> takes the same arguments. It rounds inputs to f32 and computes in f32.

=head1 ERRORS

A failed call throws an object. Its class is under
C<Math::RiceMath::Helmholtz::Error::>. All classes inherit from
L<Math::RiceMath::Helmholtz::Error>. Catch them with C<eval> and test with
C<< ->isa >>. Rethrow unexpected errors.

=over 4

=item C<InvalidInput>

An input is outside the domain of the C function. Example: a negative
temperature.

=item C<NoValue>

The calculation has no value for these inputs.

=item C<NoConvergence>

A solver did not converge.

=item C<NullPointer>

The C library got a null pointer.

=item C<Panic>

The Rust core panicked.

=item C<UnknownError>

The C status code has no known kind.

=item C<LibraryNotFound>

The shared library file is missing. The message names
C<RICEMATH_HELMHOLTZ_LIB> and the fallback path.

=back

Methods: C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, and the
zero-based C<position> (undefined when absent). The fields C<expected>,
C<found>, C<index>, C<expected_value> and C<found_value> are undefined unless
the detail bit is set. An exception stringifies to a message. No global error
state is used.

=head1 NUMBER TYPES AND ACCURACY

Inputs are Perl numbers. Scalar results are plain numbers. Other results are
hashrefs with flat keys. Nested C records use prefixes, not nested hashrefs.

The unsuffixed function computes in f64. The C<_f32> function rounds inputs to
f32 and computes in f32. Both keep the bits of the Rust core. Perl gets f32
results promoted to its own numeric type. Equation validity stays the duty of
the caller.

=head1 SEE ALSO

L<Math::RiceMath::Helmholtz::Error>, L<Math::RiceMath::Helmholtz::FFI>,
L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report bugs at L<https://github.com/ricemath/ricemath-helmholtz/issues>.
Read the documentation at L<https://metacpan.org/pod/Math::RiceMath::Helmholtz>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. See L<https://justanyone.com>.

This library is licensed under MIT OR Apache-2.0.

=cut
