function result = saturation_slopes_f32(fluid, t, liquid0, vapor0)
% SATURATION_SLOPES_F32 C function rm_helmholtz_saturation_slopes_f32.
%   Input: fluid (scalar struct with C header field names); t (real scalar); liquid0 (real scalar); vapor0 (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.saturation_slopes_f32(fluid, t, liquid0, vapor0)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('saturation_slopes_f32', fluid, t, liquid0, vapor0);
end
