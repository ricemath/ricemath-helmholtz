use strict;
use warnings;
my $bin = 'perl/t';
my $out = do {
    local $ENV{RICEMATH_REPLAY_CHILD} = 1;
    local $ENV{RICEMATH_HELMHOLTZ_RESULTS} = undef;
    open my $ph, '-|', $^X, "-Iperl/lib", "$bin/10-replay.t" or die "cannot start: $!";
    my $text = do { local $/ = undef; <$ph> };
    close $ph;
    $text;
};
print "LEN=", length($out), " STATUS=$?\n";
print $out;
