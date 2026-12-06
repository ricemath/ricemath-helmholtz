function result = virial_b_dt_f32(fluid, t)
% VIRIAL_B_DT_F32 C function rm_helmholtz_virial_b_dt_f32.
%   Input: fluid (scalar struct with C header field names); t (real scalar). Output: single scalar.
%   RESULT = ricemath.helmholtz.virial_b_dt_f32(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('virial_b_dt_f32', fluid, t);
end
