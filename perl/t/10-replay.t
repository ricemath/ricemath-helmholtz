package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay     ();
use File::Temp qw(tempfile);

my $results_var = 'RICEMATH_HELMHOLTZ_RESULTS';

# Given the stream variable is unset, when this file runs, then it skips and the reason names the variable.
# RICEMATH_REPLAY_CHILD marks the child run, so the child does not start another child.
if ( !$ENV{RICEMATH_REPLAY_CHILD} ) {
    my $child_output = do {
        local $ENV{RICEMATH_REPLAY_CHILD} = 1;
        local $ENV{$results_var} = undef;
        # The child gets the parent's @INC, so it finds the module under test as well as t/lib.
        open my $ph, '-|', $^X, ( map { "-I$_" } @INC ), "$Bin/10-replay.t"
            or croak "cannot start the child run: $!";
        my $text = do { local $/ = undef; <$ph> };
        close $ph;
        $text;
    };
    like(
        $child_output,
        qr/\#\s*skip\b.*RICEMATH_HELMHOLTZ_RESULTS/xmsi,
        'unset stream variable skips with a reason that names it'
    );
}

SKIP: {
    skip "$results_var is not set: the replay needs the Rust fixture result stream", 1
        if !$ENV{$results_var};
    my ( $rows, $end ) = Replay::read_rows( $ENV{$results_var} );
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

    # Given a real row, when its reference bits, code or field change, then replay detects it.
    for my $index ( 5, 6, 7 ) {
        my @changed = @{ $rows->[0] };
        $changed[$index] = $index == 5 ? '-' : $index == 6 ? 3 : 'changed';
        ok( defined Replay::compare_call( \@changed ), "detect changed column $index" );
    }
}

# Given a malformed stream, when read, then missing, repeated or incorrect END is rejected.
for my $case (
    [ q{},              'END is missing' ],
    [ "END 1\n",        'R count differs from END' ],
    [ "END 0\nEND 0\n", 'row after END' ],
    [ "END 0\nR\n",     'row after END' ],
    [ "R\n",            'invalid R line' ],
    )
{
    my ( $fh, $path ) = tempfile( UNLINK => 1 );
    print {$fh} $case->[0] or croak $!;
    close $fh              or croak $!;
    my $error = dies { Replay::read_rows($path); };
    like( $error, qr/\Q$case->[1]\E/xms, $case->[1] );
}

done_testing;
1;
