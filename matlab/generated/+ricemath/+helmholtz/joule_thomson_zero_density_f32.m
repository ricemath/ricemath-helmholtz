function result = joule_thomson_zero_density_f32(fluid, t)
% JOULE_THOMSON_ZERO_DENSITY_F32 C function rm_helmholtz_joule_thomson_zero_density_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   RESULT = ricemath.helmholtz.joule_thomson_zero_density_f32(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('joule_thomson_zero_density_f32', fluid, t);
end
