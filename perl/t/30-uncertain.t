package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Helmholtz ();

# Same synthetic terms as tests/uncertain.rs: not a real-fluid model.
my @terms = ( { n => -4.0, t => 1.5 }, { n => 1.25, t => 2.5 }, { n => 0.75, t => 1.75 } );
my ( $tc, $xc ) = ( 250.0, 2.0e6 );
my %crit = map { $_ => 1 } qw(ancillary_pressure ancillary_pressure_dt ancillary_liquid_density
    ancillary_liquid_density_dt ancillary_vapor_density ancillary_vapor_density_dt);
my @names = ( sort( keys %crit ), qw(surface_tension surface_tension_dt) );

sub run {
    my ( $name, $t, $suffix ) = @_;
    my $f = Math::RiceMath::Helmholtz->can( $name . ( $suffix // q{} ) );
    return $crit{$name} ? $f->( \@terms, $tc, $xc, $t ) : $f->( \@terms, $tc, $t );
}
sub bits { my ($x) = @_; return unpack 'H*', pack 'd', $x; }

# Given tests/data/uncertain_reference.tsv, when measured hashes reach the Perl names, then results agree.
sub slurp {
    my ($path) = @_;
    return q{} if !-e $path;
    open my $handle, '<', $path or croak "$path: $!";
    my $content = do { local $/ = undef; <$handle> };
    close $handle or croak $!;
    return $content;
}
my $reference = slurp('tests/data/uncertain_reference.tsv');
my $rows      = 0;
for my $line ( split /\n/xms, $reference ) {
    my ( $kind, $name, $t, $u, $g, $want ) = split /\t/xms, $line;
    next if $kind ne 'anc';
    my $r = run( $name, { value => $t, std_dev => $u } );
    ok( abs( $r->{std_dev} - $want ) <= 1e-9 * abs $want, "$name std_dev $t $u" );
    ok( abs( $r->{gradient}[0] - $g ) <= 1e-9 * abs $g,   "$name gradient $t $u" );
    is( bits( $r->{value} ), bits( run( $name, $t ) ), "$name nominal bits" );
    $rows++;
}
is( $rows, length $reference ? 48 : 0, 'all reference rows' );
for my $name (@names) {
    my $exact = run( $name, { value => 200, std_dev => 0 } );
    is( $exact->{std_dev},       0,                         "$name all exact" );
    is( bits( $exact->{value} ), bits( run( $name, 200 ) ), "$name exact bits" );
    ok( !ref run( $name, 200 ), "$name plain return stays a number" );
}

# Given invalid inputs, when Perl evaluates the call, then the error names std_dev or the correlation loss.
for my $bad ( -1, 9**9**9, -sin 9**9**9 ) {
    my $e = dies { run( 'ancillary_pressure', { value => 200, std_dev => $bad } ) };
    like( "$e", qr/std_dev/xms, "bad std_dev $bad" );
}
my $uncertain = bless { value => 200, std_dev => 1 }, 'Math::RiceMath::Uncertain';
like( dies { run( 'surface_tension', $uncertain ) }, qr/correlations/xms, 'Uncertain object' );
like( dies { run( 'surface_tension', { value => 300, std_dev => 1 } ) },
    qr/\bt\b/xms, 'out of range' );

# Given a nominal value near the limit, when Perl evaluates the call, then near_limit is warned.
my @warn;
{
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r = run( 'ancillary_pressure', { value => 249.9, std_dev => 0.2 } );
    ok( defined $r->{value} && defined $r->{std_dev}, 'full result' );
    is( scalar @warn, 1, 'one warning' );
    like( $warn[0], qr/near_limit:\x20t/xms, 'near_limit names t' );
    @warn = ();
    run( 'ancillary_pressure', { value => 200, std_dev => 0.2 } );
    is( \@warn, [], 'no warning in range' );
}

# Given a jump, when the only output is lost, then the call raises an error.
my $jump = dies {
    Math::RiceMath::Helmholtz::surface_tension_dt( [ { n => 1.0, t => 1.5 } ],
        $tc, { value => $tc, std_dev => 0.1 } );
};
like( "$jump", qr/unavailable/xms, 'unavailable' );
my $fine = Math::RiceMath::Helmholtz::surface_tension( [ { n => 1.0, t => 0.5 } ],
    $tc, { value => 249, std_dev => 0.1 } );
ok( $fine->{value} > 0, 'unaffected call' );

# Given f32, when a record is passed, then the nominal bits match the plain call.
my $single = Math::RiceMath::Helmholtz::ancillary_pressure_f32( \@terms, $tc, $xc,
    { value => 200, std_dev => 0.5 } );
is( $single->{value}, Math::RiceMath::Helmholtz::ancillary_pressure_f32( \@terms, $tc, $xc, 200 ),
    'f32 nominal' );

# Given docs/perl.md, then plain use comes first and the uncertainty section follows.
my $text = slurp('docs/perl.md') || slurp('../docs/perl.md');
SKIP: {
    skip 'docs/perl.md is not in the distribution', 5 if !length $text;
    my $at = index $text, '### Measured inputs';
    ok( $at > 0, 'uncertainty section' );
    unlike( substr( $text, 0, $at ), qr/uncertain|std_dev/ixms, 'plain use first' );
    my $rest = substr $text, $at;
    like( $rest, qr/plain\x20calls\x20do\x20not\x20change/ixms, 'plain calls unchanged' );
    like( $rest, qr/independent/xms,                            'independence' );
    like( $rest, qr/gradient/xms,                               'gradient' );
}

done_testing;
1;
