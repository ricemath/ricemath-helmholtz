package Math::RiceMath::Helmholtz;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Helmholtz::FFI ();
use File::Basename                 qw(dirname);
use File::Spec                     ();
our $VERSION = 'v0.1.2';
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

Math::RiceMath::Helmholtz - Helmholtz energy equations of state over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Helmholtz qw(surface_tension);
    my $sigma = surface_tension([{ n => 0.125, t => 1.25 }], 400, 300);

=head1 DESCRIPTION

Functions follow Rust argument order and molar SI units. Terms are arrayrefs of
hashrefs with fields from the C header. Ideal, residual and fluid inputs are
hashrefs; nested terms are arrayrefs (empty arrays are allowed). A fluid embeds
C<ideal> and C<residual> hashrefs. Every field of the C input is required except
array lengths, which are calculated. Results are scalars or hashrefs with C
result field names. Each function also has a C<_f32> twin with the same arguments.
Only requested names are exported. The C library is loaded on the first call.

=head1 NATIVE LIBRARY

Set C<RICEMATH_HELMHOLTZ_LIB> to a shared library file to select it explicitly.
A missing explicit file raises C<LibraryNotFound>. Without an override, the loader
checks optional C<Alien::RiceMath>, installed share directories, optional
C<FFI::CheckLib>, system library paths, and the checkout's C<target/release/>.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
Get native archives from L<https://github.com/ricemath/ricemath-helmholtz/releases>.

=head1 FUNCTIONS

Arguments follow the function table order: terms first, then scalar Rust arguments.
Derivative results contain C<a, a_d, a_t, a_dd, a_dt, a_tt>; spinodals contain
C<rho_v, rho_l>; saturation results contain C<t, rho_l, rho_v, iterations>.

C<ancillary_pressure> / C<ancillary_pressure_f32>: C<terms, t_crit, p_crit, t>.

C<ancillary_liquid_density> / C<ancillary_liquid_density_f32>: C<terms, t_crit, rho_crit, t>.

C<ancillary_vapor_density> / C<ancillary_vapor_density_f32>: C<terms, t_crit, rho_crit, t>.

C<surface_tension> / C<surface_tension_f32>: C<terms, t_crit, t>.

C<surface_tension_dt> / C<surface_tension_dt_f32>: C<terms, t_crit, t>.

C<ancillary_pressure_dt> / C<ancillary_pressure_dt_f32>: C<terms, t_crit, p_crit, t>.

C<ancillary_liquid_density_dt> / C<ancillary_liquid_density_dt_f32>: C<terms, t_crit, rho_crit, t>.

C<ancillary_vapor_density_dt> / C<ancillary_vapor_density_dt_f32>: C<terms, t_crit, rho_crit, t>.

C<alpha0> / C<alpha0_f32>: C<ideal, delta, tau>.

C<sinh_cosh_terms> / C<sinh_cosh_terms_f32>: C<sinh, cosh, tau>.

C<power_terms> / C<power_terms_f32>: C<terms, delta, tau>.

C<gauss_terms> / C<gauss_terms_f32>: C<terms, delta, tau>.

C<nonanalytic_terms> / C<nonanalytic_terms_f32>: C<terms, delta, tau>.

C<alphar> / C<alphar_f32>: C<res, delta, tau>.

C<double_exp_terms> / C<double_exp_terms_f32>: C<terms, delta, tau>.

C<density_pt> / C<density_pt_f32>: C<fluid, p, t, phase>.

C<spinodal_densities> / C<spinodal_densities_f32>: C<fluid, t>.

C<saturation_p> / C<saturation_p_f32>: C<fluid, p, t0, rho_l0, vapor_start>.

C<ancillary_temperature> / C<ancillary_temperature_f32>: C<terms, t_crit, p_crit, t_min, p>.

C<saturation_p_from_ancillary> / C<saturation_p_from_ancillary_f32>:
C<fluid, pressure, liquid, vapor, t_min, p>.

C<state_derived> / C<state_derived_f32>: C<fluid, t, rho>.

C<state> / C<state_f32>: C<fluid, t, rho>.

C<vaporization> / C<vaporization_f32>: C<fluid, t, rho_l0, rho_v0>.

C<saturation_slopes> / C<saturation_slopes_f32>: C<fluid, t, liquid0, vapor0>.

C<saturation_t> / C<saturation_t_f32>: C<fluid, t, rho_l0, vapor_start>.

C<flash_pt> / C<flash_pt_f32>: C<fluid, p, t>.

C<flash_ph> / C<flash_ph_f32>: C<fluid, p, h, t_lo, t_hi>.

C<flash_ps> / C<flash_ps_f32>: C<fluid, p, s, t_lo, t_hi>.

C<flash_tq> / C<flash_tq_f32>: C<fluid, t, quality, rho_l0, vapor_start>.

C<flash_pq> / C<flash_pq_f32>: C<fluid, p, quality, t0, rho_l0, vapor_start>.

C<flash_trho> / C<flash_trho_f32>: C<fluid, t, rho, rho_l0, vapor_start>.

C<virial_b> / C<virial_b_f32>: C<fluid, t>.

C<virial_c> / C<virial_c_f32>: C<fluid, t>.

C<boyle_temperature> / C<boyle_temperature_f32>: C<fluid, t_lo, t_hi>.

C<virial_b_dt> / C<virial_b_dt_f32>: C<fluid, t>.

C<joule_thomson_zero_density> / C<joule_thomson_zero_density_f32>: C<fluid, t>.

C<joule_thomson_inversion_zero_density> / C<joule_thomson_inversion_zero_density_f32>: C<fluid, t_lo, t_hi>.

State results contain C<p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi>.
Derived results contain C<kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic>.
Saturation at temperature returns C<p, rho_l, rho_v, iterations>. Vaporization
adds C<dh, ds, dp_dt> to saturation fields prefixed C<sat_>. Slopes add
C<drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v> to vaporization
fields prefixed C<vap_> (including C<vap_sat_> saturation fields).

Pressure/temperature flash returns C<phase, rho> and state fields prefixed
C<state_>; phases are 0 liquid, 1 vapor, 2 supercritical. Enthalpy/entropy
flash returns C<t, rho, quality>; quality is NaN for a single phase.
Quality flashes return C<t, p, rho_l, rho_v, rho, u, h, s>. Density flash
returns C<phase, quality>, state fields prefixed C<state_>, and quality flash
fields prefixed C<flash_>. Its phase is 0 for a single state, 1 for two phases;
inactive fields are zero. Nested result fields use these flat prefixes.

=head1 ERRORS

Nonzero C status throws the matching L<Math::RiceMath::Helmholtz::Error>
subclass, including its structured detail. A missing shared library throws
C<Math::RiceMath::Helmholtz::Error::LibraryNotFound> and names the environment
variable and repository fallback path. No process-global error state is used.

=head1 LICENSE

MIT OR Apache-2.0

=cut
