function result = nonanalytic_terms_f32(terms, delta, tau)
% NONANALYTIC_TERMS_F32 C function rm_helmholtz_nonanalytic_terms_f32.
%   Input: terms (array, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.nonanalytic_terms_f32(terms, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('nonanalytic_terms_f32', terms, delta, tau);
end
