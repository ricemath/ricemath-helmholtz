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
result field names. Each function also has a C<_f32> twin with the same arguments.
Only requested names are exported. The C library is loaded on the first call.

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

=head1 ERRORS

Nonzero C status throws the matching L<Math::RiceMath::Helmholtz::Error>
subclass, including its structured detail. A missing shared library throws
C<Math::RiceMath::Helmholtz::Error::LibraryNotFound> and names the environment
variable and repository fallback path. No process-global error state is used.

=head1 LICENSE

MIT OR Apache-2.0

=cut
