function varargout = joule_thomson_inversion_zero_density_f32(fluid, t_lo, t_hi)
% JOULE_THOMSON_INVERSION_ZERO_DENSITY_F32 C function rm_helmholtz_joule_thomson_inversion_zero_density_f32.
%   Input: fluid (struct, see docs/c-api.md); t_lo (scalar, see docs/c-api.md); t_hi (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.joule_thomson_inversion_zero_density_f32(fluid, t_lo, t_hi)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('joule_thomson_inversion_zero_density_f32', fluid, t_lo, t_hi);
end
