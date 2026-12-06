function result = spinodal_densities_f32(fluid, t)
% SPINODAL_DENSITIES_F32 C function rm_helmholtz_spinodal_densities_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.spinodal_densities_f32(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('spinodal_densities_f32', fluid, t);
end
