function varargout = nonanalytic_terms(terms, delta, tau)
% NONANALYTIC_TERMS C function rm_helmholtz_nonanalytic_terms.
%   Input: terms (array, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.nonanalytic_terms(terms, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('nonanalytic_terms', terms, delta, tau);
end
