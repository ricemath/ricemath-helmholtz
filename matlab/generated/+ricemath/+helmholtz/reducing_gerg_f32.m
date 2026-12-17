function varargout = reducing_gerg_f32(x, pure, pairs)
% REDUCING_GERG_F32 C function rm_helmholtz_reducing_gerg_f32.
%   Input: x (vec, see docs/c-api.md); pure (shared, see docs/c-api.md); pairs (array, see docs/c-api.md). Output: struct with fields dt_dx, drho_dx, out.
%   [RESULT, ERR] = ricemath.helmholtz.reducing_gerg_f32(x, pure, pairs)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('reducing_gerg_f32', x, pure, pairs);
end
