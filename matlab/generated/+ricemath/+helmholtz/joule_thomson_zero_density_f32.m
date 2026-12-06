function varargout = joule_thomson_zero_density_f32(fluid, t)
% JOULE_THOMSON_ZERO_DENSITY_F32 C function rm_helmholtz_joule_thomson_zero_density_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.joule_thomson_zero_density_f32(fluid, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('joule_thomson_zero_density_f32', fluid, t);
end
