package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Helmholtz
    qw(reducing_gerg reducing_lj mixture_alpha departure mixture_alpha_departure);
plan skip_all => 'repository reference data required'
    if !-d File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );

sub records {
    my ( $keys, @rows ) = @_;
    my @records;
    for my $row (@rows) { my %r; @r{ @{$keys} } = @{$row}; push @records, \%r; }
    return \@records;
}
my $pure = records( [qw(t_c rho_c)], [ 200, 8000 ], [ 300, 5000 ], [ 400, 3000 ] );
my $gp   = records(
    [qw(beta_t gamma_t beta_v gamma_v)],
    [ 1.25,   .875,  .75,   1.125 ],
    [ .875,   1.25,  1.5,   .75 ],
    [ 1.0625, .9375, .9375, 1.0625 ]
);
my $lj = records( [qw(zeta_t zeta_v)], [ -12.5, 2**-16 ], [ 8, -( 2**-17 ) ], [ 4, 2**-18 ] );
my $pw = records(
    [qw(n d t l gamma)],
    [ .5,    1, .5,  0, 0 ],
    [ -.25,  2, 1.5, 1, 1 ],
    [ -.125, 3, .75, 0, 0 ]
);
my $gg = records(
    [qw(n d t eta epsilon beta gamma)],
    [ .375, 2, 1.25, 1,    .5,  .75, .5 ],
    [ .625, 1, 2,    .5,   .25, .25, .75 ],
    [ -.5,  3, 1,    1.25, .5,  .5,  .25 ]
);
my @pairs = (
    { f => .75,  power => [ @{$pw}[ 0, 1 ] ], gerg => [ $gg->[0] ] },
    { f => 1.25, power => [ @{$pw}[ 0, 1 ] ], gerg => [ $gg->[0] ] },
    { f => 1,    power => [ $pw->[2] ], gerg => [ @{$gg}[ 1, 2 ] ] }
);
my @data = (
    [ .5,  -.25, 2.5, .75,  -.5, 1.5, 2,  .5,   -1.25 ],
    [ -1,  .5,   3,   -.25, 1.5, .5,  1,  -.75, -.5 ],
    [ .25, 1,    3.5, .125, 2,   2,   .5, .25,  -1.75 ]
);
my @components;

for my $i ( 0 .. 2 ) {
    my $d = $data[$i];
    push @components,
        {
        critical => $pure->[$i],
        ideal    => {
            a1     => $d->[0],
            a2     => $d->[1],
            c      => $d->[2],
            power  => [ { n => $d->[3], t     => $d->[4] } ],
            planck => [ { v => $d->[5], theta => $d->[6] } ]
        },
        residual => {
            power =>
                records( [qw(n d t l gamma)], [ $d->[7], 1, .5, 0, 0 ], [ $d->[8], 2, 1.5, 1, 1 ] ),
            gauss       => [],
            nonanalytic => []
        }
        };
}
my %fractions = ( binary => [ .25, .75 ], ternary => [ .25, .375, .375 ], pure => [ 1, 0 ] );
my @derivs    = qw(a a_d a_t a_dd a_dt a_tt);
my ( %results, %seen );
for my $case ( sort keys %fractions ) {
    my $x = $fractions{$case};
    my $n = @{$x};
    my $p = [ @pairs[ 0 .. ( $n * ( $n - 1 ) / 2 - 1 ) ] ];
    my $c = [ @components[ 0 .. $n - 1 ] ];
    my $r = { t_r => 320, rho_r => 5120 };
    $results{"reducing_gerg/$case"}
        = reducing_gerg( $x, [ @{$pure}[ 0 .. $n - 1 ] ], [ @{$gp}[ 0 .. $#{$p} ] ] );
    $results{"reducing_lj/$case"}
        = reducing_lj( $x, [ @{$pure}[ 0 .. $n - 1 ] ], [ @{$lj}[ 0 .. $#{$p} ] ] );
    $results{"mixture_alpha/$case"}           = mixture_alpha( $x, $c, $r, .5, 1.25 );
    $results{"departure/$case"}               = departure( $x, $p, 1.25, .875 );
    $results{"mixture_alpha_departure/$case"} = mixture_alpha_departure( $x, $c, $r, .5, 1.25, $p );
}

sub near {
    my ( $got, $want, $label ) = @_;
    return ok( abs( $got - $want ) <= 64 * 2**-52 * ( abs($want) > 1 ? abs($want) : 1 ), $label );
}

# Given generated reference rows, when all five interfaces run, then values and composition derivatives agree.
for my $file (qw(mixture.tsv departure.tsv)) {
    open my $fh, '<', File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', $file ) or croak $!;
    my @lines = <$fh>;
    close $fh or croak $!;
    for my $line (@lines) {
        chomp $line;
        next if $line =~ /\A(?:\#|function)/xms;
        my ( $fn, $case, @fields ) = split /\t/xms, $line;
        my $r = $results{"$fn/$case"};
        $seen{$fn}++;
        if ( $file eq 'mixture.tsv' ) {
            my ( $out, $index, $want ) = @fields;
            my %key
                = ( dt_r => 'dt_dx', drho_r => 'drho_dx', da0 => 'ideal_dx', dar => 'residual_dx' );
            my $got
                = exists $key{$out}                     ? $r->{ $key{$out} }->[$index]
                : $out eq 'ideal' || $out eq 'residual' ? $r->{$out}->{ $derivs[$index] }
                :                                         $r->{$out};
            near( $got, $want, "$fn $case $out $index" );
        }
        else {
            my $d   = $fn eq 'departure' ? $r       : $r->{residual};
            my $dx  = $fn eq 'departure' ? $r->{dx} : $r->{residual_dx};
            my @got = ( ( map { $d->{$_} } @derivs ), @{$dx} );
            is( scalar @got, scalar @fields, "$fn $case output count" );
            near( $got[$_], $fields[$_], "$fn $case field $_" ) for 0 .. $#fields;
        }
    }
}
is( [ sort keys %seen ],
    [ sort qw(reducing_gerg reducing_lj mixture_alpha departure mixture_alpha_departure) ],
    'five interfaces replayed'
);

# Given invalid fractions or array lengths, when called, then the binding throws before returning output.
for my $run (
    sub { reducing_gerg( [ .5, .75 ], [ @{$pure}[ 0, 1 ] ], [ $gp->[0] ] ) },
    sub { reducing_lj( [ .5, .75 ], [ @{$pure}[ 0, 1 ] ], [ $lj->[0] ] ) },
    sub {
        mixture_alpha(
            [ .5, .75 ],
            [ @components[ 0, 1 ] ],
            { t_r => 320, rho_r => 5120 },
            .5, 1.25
        );
    },
    sub { departure( [ .5, .75 ], [ $pairs[0] ], 1.25, .875 ) },
    sub {
        mixture_alpha_departure(
            [ .5, .75 ],
            [ @components[ 0, 1 ] ],
            { t_r => 320, rho_r => 5120 },
            .5, 1.25, [ $pairs[0] ]
        );
    },
    sub { reducing_gerg( [ .25, .75 ], [], [ $gp->[0] ] ) }
    )
{
    isa_ok( dies { $run->() }, ['Math::RiceMath::Helmholtz::Error::InvalidInput'] );
}

# Given a single component and no pairs, when called, then empty pair storage is safe.
is( reducing_gerg( [1], [ $pure->[0] ], [] )->{t_r}, 200, 'single component reducing temperature' );
is( reducing_lj( [1], [ $pure->[0] ], [] )->{rho_r}, 8000, 'single component reducing density' );
is( departure( [1], [], 0, 1 )->{a},                 0,    'empty departure at zero density' );

# Given a missing pair, bad reduced state or wrong arity, then the call is refused.
isa_ok(
    dies { departure( [ .25, .75 ], [], 1, 1 ) },
    ['Math::RiceMath::Helmholtz::Error::InvalidInput']
);
isa_ok( dies { mixture_alpha( [1], [ $components[0] ], { t_r => 320, rho_r => 5120 }, -1, 1 ) },
    ['Math::RiceMath::Helmholtz::Error::InvalidInput'] );
like( dies { departure( [1], [], 1 ) }, qr/expects/xms, 'wrong arity is refused' );
done_testing;
1;
