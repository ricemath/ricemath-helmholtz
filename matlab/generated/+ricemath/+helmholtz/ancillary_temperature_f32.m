function result = ancillary_temperature_f32(terms, t_crit, p_crit, t_min, p)
% ANCILLARY_TEMPERATURE_F32 C function rm_helmholtz_ancillary_temperature_f32.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); p_crit (real scalar); t_min (real scalar); p (real scalar). Output: single scalar.
%   RESULT = ricemath.helmholtz.ancillary_temperature_f32(terms, t_crit, p_crit, t_min, p)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_temperature_f32', terms, t_crit, p_crit, t_min, p);
end
