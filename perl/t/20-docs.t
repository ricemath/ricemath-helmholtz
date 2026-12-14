package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec                ();
use FindBin                   ();
use Math::RiceMath::Helmholtz ();

my $checkout = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $checkout, '.git' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "cannot close $path: $!";
    return $text;
}

my $root   = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );

# Given the document, when checked, then its Perl block is the complete runnable example.
my ($code) = $doc =~ /```perl\n(.*?)```/xms;
is( $code, read_text($script), 'document Perl block equals example.pl' );
for my $name (@Math::RiceMath::Helmholtz::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/xms, "$name documented" );
}

# Given the example, when run, then every output line equals the marked document block.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*```text\n(.*?)```/xms;
ok( defined $expected, 'expected output block exists' );
open my $pipe, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "cannot run example: $!";
my $actual = do { local $/ = undef; <$pipe> };
ok( close($pipe), 'example exits successfully' );
my @expected = split /\n/xms, $expected // q{}, -1;
my @actual   = split /\n/xms, $actual   // q{}, -1;
is( scalar @actual, scalar @expected, 'output line count' );

for my $line ( 0 .. $#expected ) {
    is( $actual[$line], $expected[$line], 'example output line ' . ( $line + 1 ) );
}
done_testing;
1;
