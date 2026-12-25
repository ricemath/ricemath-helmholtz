package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;
plan skip_all => "reference data of the repository required"
    if !-d File::Spec->catdir( $FindBin::Bin, "..", "..", "tests", "data" );
use Math::RiceMath::Helmholtz qw(water_viscosity water_viscosity_enhanced water_conductivity
    water_conductivity_enhanced melting_pressure melting_range sublimation_pressure);

# Given the reference files of tests/data (read in place), when each function runs, then it agrees.
sub rows {
    my ($name) = @_;
    open my $fh, '<', File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', $name ) or croak $!;
    my @lines;
    while ( my $line = <$fh> ) {
        chomp $line;
        push @lines, $line if length $line && $line !~ /\A\#/xms;
    }
    close $fh or croak $!;
    my @head = split /\t/xms, shift @lines;
    my @out;
    for my $line (@lines) {
        my @f = split /\t/xms, $line;
        my %row;
        @row{@head} = @f;
        push @out, \%row;
    }
    return @out;
}

sub near {
    my ( $got, $want, $rel, $label ) = @_;
    return ok( abs( $got - $want ) <= $rel * abs($want), $label ) || diag("got $got want $want");
}
my %ice = ( Ih => 0, III => 1, V => 2, VI => 3, VII => 4 );
for my $r ( rows('water_viscosity.tsv') ) {
    my $got
        = $r->{function} eq 'water_viscosity'
        ? water_viscosity( $r->{t}, $r->{rho} )
        : water_viscosity_enhanced( @{$r}{qw(t rho drho_dp drho_dp_ref)} );
    near( $got, $r->{o}, $r->{rel64}, "$r->{function} $r->{t} $r->{rho}" );
}
for my $r ( rows('water_conductivity.tsv') ) {
    my $got
        = $r->{function} eq 'water_conductivity'
        ? water_conductivity( $r->{t}, $r->{rho} )
        : water_conductivity_enhanced( $r->{t}, $r->{rho},
        { map { $_ => $r->{$_} } qw(cp cv viscosity drho_dp drho_dp_ref) } );
    near( $got, $r->{o}, $r->{rel64}, "$r->{function} $r->{t} $r->{rho}" );
}
for my $r ( rows('water_melting.tsv') ) {
    next if $r->{error} ne q{-};
    my $got
        = $r->{function} eq 'melting_range'
        ? melting_range( $ice{ $r->{ice} } )->{ $r->{t} ? 'hi' : 'lo' }
        : $r->{function} eq 'melting_pressure' ? melting_pressure( $ice{ $r->{ice} }, $r->{t} )
        :                                        sublimation_pressure( $r->{t} );
    near( $got, $r->{o}, 1e-9, "$r->{function} $r->{ice} $r->{t}" );
}

# Given an invalid input, when called, then InvalidInput is thrown.
my $error = dies { melting_pressure( 0, 250.165 ) };
isa_ok(
    $error,
    ['Math::RiceMath::Helmholtz::Error::InvalidInput'],
    'melting_pressure below the range dies'
);
done_testing;
1;
