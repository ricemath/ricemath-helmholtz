function varargout = double_exp_terms_f32(terms, delta, tau)
% DOUBLE_EXP_TERMS_F32 C function rm_helmholtz_double_exp_terms_f32.
%   Input: terms (array, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.double_exp_terms_f32(terms, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('double_exp_terms_f32', terms, delta, tau);
end
