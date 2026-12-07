function varargout = sinh_cosh_terms_f32(sinh, cosh, tau)
% SINH_COSH_TERMS_F32 C function rm_helmholtz_sinh_cosh_terms_f32.
%   Input: sinh (array, see docs/c-api.md); cosh (array, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.sinh_cosh_terms_f32(sinh, cosh, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('sinh_cosh_terms_f32', sinh, cosh, tau);
end
