function result = gauss_terms_f32(terms, delta, tau)
% GAUSS_TERMS_F32 C function rm_helmholtz_gauss_terms_f32.
%   Input: terms (N-by-7 real matrix, N <= 64, columns n, d, t, eta, beta, gamma, epsilon); delta (real scalar); tau (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.gauss_terms_f32(terms, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('gauss_terms_f32', terms, delta, tau);
end
