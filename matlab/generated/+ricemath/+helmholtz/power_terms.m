function result = power_terms(terms, delta, tau)
% POWER_TERMS C function rm_helmholtz_power_terms.
%   Input: terms (N-by-5 real matrix, N <= 64, columns n, d, t, l, gamma); delta (real scalar); tau (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.power_terms(terms, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('power_terms', terms, delta, tau);
end
