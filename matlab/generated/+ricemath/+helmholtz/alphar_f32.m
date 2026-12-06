function varargout = alphar_f32(residual, delta, tau)
% ALPHAR_F32 C function rm_helmholtz_alphar_f32.
%   Input: residual (struct, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.alphar_f32(residual, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('alphar_f32', residual, delta, tau);
end
