addpath('matlab/src','matlab/generated','debug-scratch/m','matlab/tests');
setenv('RICEMATH_HELMHOLTZ_RESULTS', [pwd '/target/matlab/fixture_results.tsv']);
test test_mixture verbose
