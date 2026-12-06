function result = spinodal_densities_f32(fluid, t)
% SPINODAL_DENSITIES_F32 C function rm_helmholtz_spinodal_densities_f32.
%   Input: fluid (scalar struct with C header field names); t (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.spinodal_densities_f32(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('spinodal_densities_f32', fluid, t);
end
