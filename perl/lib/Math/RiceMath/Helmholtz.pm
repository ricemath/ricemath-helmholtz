package Math::RiceMath::Helmholtz;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Helmholtz::FFI ();
our $VERSION = '0.1.0';
our @EXPORT_OK;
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
result field names. Each function also has an C<_f32> twin with the same arguments.
Only requested names are exported. The C library is loaded on the first call.

=head1 FUNCTIONS

=head2 ancillary_pressure, ancillary_pressure_f32

    ancillary_pressure($terms, $t_crit, $p_crit, $t)

Returns a scalar.

=head2 ancillary_liquid_density, ancillary_liquid_density_f32

    ancillary_liquid_density($terms, $t_crit, $rho_crit, $t)

Returns a scalar.

=head2 ancillary_vapor_density, ancillary_vapor_density_f32

    ancillary_vapor_density($terms, $t_crit, $rho_crit, $t)

Returns a scalar.

=head2 surface_tension, surface_tension_f32

    surface_tension($terms, $t_crit, $t)

Returns a scalar.

=head2 surface_tension_dt, surface_tension_dt_f32

    surface_tension_dt($terms, $t_crit, $t)

Returns a scalar.

=head2 ancillary_pressure_dt, ancillary_pressure_dt_f32

    ancillary_pressure_dt($terms, $t_crit, $p_crit, $t)

Returns a scalar.

=head2 ancillary_liquid_density_dt, ancillary_liquid_density_dt_f32

    ancillary_liquid_density_dt($terms, $t_crit, $rho_crit, $t)

Returns a scalar.

=head2 ancillary_vapor_density_dt, ancillary_vapor_density_dt_f32

    ancillary_vapor_density_dt($terms, $t_crit, $rho_crit, $t)

Returns a scalar.

=head2 alpha0, alpha0_f32

    alpha0($ideal, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 sinh_cosh_terms, sinh_cosh_terms_f32

    sinh_cosh_terms($sinh, $cosh, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 power_terms, power_terms_f32

    power_terms($terms, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 gauss_terms, gauss_terms_f32

    gauss_terms($terms, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 nonanalytic_terms, nonanalytic_terms_f32

    nonanalytic_terms($terms, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 alphar, alphar_f32

    alphar($res, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 double_exp_terms, double_exp_terms_f32

    double_exp_terms($terms, $delta, $tau)

Returns a hashref with a, a_d, a_t, a_dd, a_dt, a_tt.

=head2 density_pt, density_pt_f32

    density_pt($fluid, $p, $t, $phase)

Returns a scalar.

=head2 spinodal_densities, spinodal_densities_f32

    spinodal_densities($fluid, $t)

Returns a hashref with rho_v, rho_l.

=head2 saturation_p, saturation_p_f32

    saturation_p($fluid, $p, $t0, $rho_l0, $vapor_start)

Returns a hashref with t, rho_l, rho_v, iterations.

=head2 ancillary_temperature, ancillary_temperature_f32

    ancillary_temperature($terms, $t_crit, $p_crit, $t_min, $p)

Returns a scalar.

=head2 saturation_p_from_ancillary, saturation_p_from_ancillary_f32

    saturation_p_from_ancillary($fluid, $pressure, $liquid, $vapor, $t_min, $p)

Returns a hashref with t, rho_l, rho_v, iterations.

=head1 ERRORS

Nonzero C status throws the matching L<Math::RiceMath::Helmholtz::Error>
subclass, including its structured detail. A missing shared library throws
C<Math::RiceMath::Helmholtz::Error::LibraryNotFound> and names the environment
variable and repository fallback path. No process-global error state is used.

=head1 LICENSE

MIT OR Apache-2.0

=cut
