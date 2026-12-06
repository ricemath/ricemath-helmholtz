function result = saturation_p_from_ancillary_f32(fluid, pressure, liquid, vapor, t_min, p)
% SATURATION_P_FROM_ANCILLARY_F32 C function rm_helmholtz_saturation_p_from_ancillary_f32.
%   Input: fluid (scalar struct with C header field names); pressure (N-by-2 real matrix, N <= 64, columns n, t); liquid (N-by-2 real matrix, N <= 64, columns n, t); vapor (N-by-2 real matrix, N <= 64, columns n, t); t_min (real scalar); p (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.saturation_p_from_ancillary_f32(fluid, pressure, liquid, vapor, t_min, p)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('saturation_p_from_ancillary_f32', fluid, pressure, liquid, vapor, t_min, p);
end
