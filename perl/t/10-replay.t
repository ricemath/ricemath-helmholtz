package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();

croak 'RICEMATH_HELMHOLTZ_RESULTS must name the Rust fixture result stream'
    if !$ENV{RICEMATH_HELMHOLTZ_RESULTS};
my ( $rows, $end ) = Replay::read_rows( $ENV{RICEMATH_HELMHOLTZ_RESULTS} );
my ( %seen, $differences );
$differences = 0;

# Given the Rust stream, when every R line is replayed, then status, bits and field agree.
for my $row ( @{$rows} ) {
    my $difference = Replay::compare_call($row);
    note($difference) if defined $difference && $differences++ < 10;
    $seen{ $row->[1] . q{/} . $row->[2] }++;
}
note( scalar @{$rows} . " replayed lines; $differences differences" );
is( $differences, 0, 'all Rust fixture status codes, bits and detail fields agree' );

# Given the stream, when counted, then END agrees and every function has a line.
is( scalar @{$rows}, $end, 'R count equals END' );
for my $precision ( 53, 24 ) {
    for my $number ( 0 .. Replay::function_count() - 1 ) {
        ok( $seen{"$precision/$number"}, "$precision/$number has a fixture line" );
    }
}
done_testing;
1;
