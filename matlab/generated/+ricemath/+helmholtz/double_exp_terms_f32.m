function result = double_exp_terms_f32(terms, delta, tau)
% DOUBLE_EXP_TERMS_F32 C function rm_helmholtz_double_exp_terms_f32.
%   Input: terms (N-by-7 real matrix, N <= 64, columns n, d, t, ld, gd, lt, gt); delta (real scalar); tau (real scalar). Output: single 6-by-1 column.
%   RESULT = ricemath.helmholtz.double_exp_terms_f32(terms, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('double_exp_terms_f32', terms, delta, tau);
end
