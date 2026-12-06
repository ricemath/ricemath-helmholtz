function varargout = sinh_cosh_terms(sinh, cosh, tau)
% SINH_COSH_TERMS C function rm_helmholtz_sinh_cosh_terms.
%   Input: sinh (array, see docs/c-api.md); cosh (array, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.sinh_cosh_terms(sinh, cosh, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('sinh_cosh_terms', sinh, cosh, tau);
end
