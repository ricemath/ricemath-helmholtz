function result = nonanalytic_terms(terms, delta, tau)
% NONANALYTIC_TERMS C function rm_helmholtz_nonanalytic_terms.
%   Input: terms (array, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.nonanalytic_terms(terms, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('nonanalytic_terms', terms, delta, tau);
end
