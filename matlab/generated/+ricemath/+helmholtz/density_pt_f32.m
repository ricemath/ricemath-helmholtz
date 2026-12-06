function result = density_pt_f32(fluid, p, t, phase)
% DENSITY_PT_F32 C function rm_helmholtz_density_pt_f32.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md); phase (scalar, see docs/c-api.md). Output: single scalar.
%   RESULT = ricemath.helmholtz.density_pt_f32(fluid, p, t, phase)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('density_pt_f32', fluid, p, t, phase);
end
