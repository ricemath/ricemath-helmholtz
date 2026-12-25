package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;
plan skip_all => "reference data of the repository required"
    if !-d File::Spec->catdir( $FindBin::Bin, "..", "..", "tests", "data" );
use Math::RiceMath::Helmholtz qw(critical_point critical_point_f32 saturation_t_from_ancillary
    saturation_t_from_spinodal saturation_t_from_spinodal_f32);

# Given the reference files of tests/data and tests/fixtures (read in place), when each function runs, then it agrees.
sub tsv {
    my ( $dir, $name ) = @_;
    open my $fh, '<', File::Spec->catfile( $Bin, '..', '..', 'tests', $dir, $name ) or croak $!;
    my @lines;
    while ( my $line = <$fh> ) {
        chomp $line;
        push @lines, $line if length $line && $line !~ /\A\#/xms;
    }
    close $fh or croak $!;
    return @lines;
}
my @cases = map { [ split /\t/xms ] } tsv( 'fixtures', 'cases.tsv' );

sub tfield {
    my ( $kind, $code, $name ) = @_;
    for my $c (@cases) {
        return $c->[3] if $c->[0] eq $kind && $c->[1] == $code && $c->[2] eq $name;
    }
    return croak "no $kind $code $name";
}

sub pairs {
    my ( $text, @keys ) = @_;
    return [] if $text eq q{-};
    my @res;
    for my $item ( split /;/xms, $text ) {
        my @v = split /,/xms, $item;
        my %h;
        @h{@keys} = @v[ 0 .. $#keys ];
        push @res, \%h;
    }
    return \@res;
}

sub fluid {
    my ($code) = @_;
    my %f = map { $_ => tfield( 'fluid', $code, $_ ) }
        qw(t_red rho_red r molar_mass t_crit p_crit rho_crit rho_max);
    my @c  = split /,/xms, tfield( 'ideal', $code, 'const' );
    my $ic = tfield( 'fluid', $code, 'ideal' );
    my $pc = tfield( 'fluid', $code, 'power' );
    my $gc = tfield( 'fluid', $code, 'gauss' );
    my $nc = tfield( 'fluid', $code, 'nonanalytic' );
    $f{ideal} = {
        a1     => $c[0],
        a2     => $c[1],
        c      => $c[2],
        power  => pairs( tfield( 'ideal', $ic, 'power' ), qw(n t) ),
        planck => pairs( tfield( 'ideal', $ic, 'planck' ), qw(v theta) ),
    };
    $f{residual} = {
        power => pairs( tfield( 'power', $pc, 'terms' ), qw(n d t l gamma) ),
        gauss => $gc ? pairs( tfield( 'gauss', $gc, 'terms' ), qw(n d t eta beta gamma epsilon) )
        : [],
        nonanalytic => $nc
        ? pairs( tfield( 'nonanalytic', $nc, 'terms' ), qw(n a b beta big_a big_b big_c big_d) )
        : [],
    };
    return \%f;
}

sub near {
    my ( $got, $want, $rel, $label ) = @_;
    return ok( abs( $got - $want ) <= $rel * abs($want), $label ) || diag("got $got want $want");
}
my %seen;
for my $line ( tsv( 'data', 'critical_point.tsv' ) ) {
    my ( $fn, $code, $t, $out, $o ) = split /\t/xms, $line;
    next if $fn eq 'function';
    my $f = fluid($code);
    my ( $r, $key );
    if ( $fn eq 'critical_point' ) {
        $r   = critical_point( $f, 1.02 * $f->{t_red}, 1.04 * $f->{rho_red} );
        $key = (qw(t rho))[$out];
    }
    else {
        $r
            = $fn eq 'saturation_t_from_spinodal'
            ? saturation_t_from_spinodal( $f, $t )
            : saturation_t_from_ancillary(
            $f,
            pairs( tfield( 'ancillary', 2, 'terms' ), qw(n t) ),
            pairs( tfield( 'ancillary', 3, 'terms' ), qw(n t) ), $t
            );
        $key = (qw(p rho_l rho_v))[$out];
    }
    near( $r->{$key}, $o, 1e-9, "$fn $code $t $key" );
    $seen{$fn}++;
}
is( [ sort keys %seen ],
    [qw(critical_point saturation_t_from_ancillary saturation_t_from_spinodal)],
    'all three covered'
);

# Given the f32 twins, when called, then they agree at the f32 tolerance.
my $f1 = fluid(1);
near( critical_point_f32( $f1, 1.02 * $f1->{t_red}, 1.04 * $f1->{rho_red} )->{t},
    404.45329314075911, 2e-2, 'critical f32' );
near( saturation_t_from_spinodal_f32( $f1, 242.67198181152344 )->{p},
    150249.86991505206, 2e-2, 'spinodal f32' );

# Given an invalid input, when called, then InvalidInput is thrown.
my $e = dies { critical_point( $f1, -1, $f1->{rho_red} ) };
isa_ok( $e, ['Math::RiceMath::Helmholtz::Error::InvalidInput'], 'bad t0' );
$e = dies { saturation_t_from_spinodal( $f1, -1 ) };
isa_ok( $e, ['Math::RiceMath::Helmholtz::Error::InvalidInput'], 'bad t' );
done_testing;
1;
