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

# Given every exported function, when the page is read, then it has its own section with all 7 fields.
my @fields = ( 'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' );
my ($functions) = $doc =~ /^[#][#][ ]Functions\n(.*?)^[#][#][ ]Errors\n/xms;
ok( defined $functions, 'Functions section exists' );
for my $name ( grep { !/_f32\z/xms } @Math::RiceMath::Helmholtz::EXPORT_OK ) {
    my ($section) = ( $functions // q{} ) =~ /^[#]{3}[ ]`\Q$name\E`\n(.*?)(?=^[#]{2,3}[ ]|\z)/xms;
    ok( defined $section, "$name has its own section" );
    next if !defined $section;
    for my $field (@fields) {
        like( $section, qr/^-[ ]\*\*\Q$field\E:\*\*/xms, "$name has $field" );
    }
    like( $section, qr/[|][ ]Name[ ][|][ ]Type[ ][|][ ]Unit[ ][|][ ]Meaning[ ][|][ ]Limits[ ][|]/xms,
        "$name has an inputs table" );
}

# Given the page, when read, then it has the marker, the footer, every heading and no internal term.
like( $doc, qr/^<!--[ ]user-page[ ]-->\n\z/xms,   'page ends with the user-page marker' );
like( $doc, qr{https://justanyone[.]com}xms,      'page has the home page footer' );
for my $heading ( 'Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy',
    'Release notes', 'Help', 'Technical notes' )
{
    like( $doc, qr/^[#][#][ ]\Q$heading\E\n/xms, "heading $heading exists" );
}
my ($main) = split /\n[#][#][ ]Technical[ ]notes\n/xms, $doc;
for my $heading ( 'Status', 'Why this route', 'Lint and tests' ) {
    unlike( $doc, qr/^[#][#][ ]\Q$heading\E\n/xms, "no internal section $heading" );
}
for my $word ( 'PLAN.md', 'dev-0', 'mutants', 'fixture', 'route O', 'route X', 'names no overlap' ) {
    unlike( $main, qr/\Q$word\E/xmsi, "no internal term $word" );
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
