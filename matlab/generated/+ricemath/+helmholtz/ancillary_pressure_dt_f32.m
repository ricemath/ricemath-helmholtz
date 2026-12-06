function result = ancillary_pressure_dt_f32(terms, t_crit, p_crit, t)
% ANCILLARY_PRESSURE_DT_F32 C function rm_helmholtz_ancillary_pressure_dt_f32.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); p_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   RESULT = ricemath.helmholtz.ancillary_pressure_dt_f32(terms, t_crit, p_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_pressure_dt_f32', terms, t_crit, p_crit, t);
end
