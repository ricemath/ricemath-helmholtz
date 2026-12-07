function varargout = alpha0_f32(ideal, delta, tau)
% ALPHA0_F32 C function rm_helmholtz_alpha0_f32.
%   Input: ideal (struct, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.alpha0_f32(ideal, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('alpha0_f32', ideal, delta, tau);
end
