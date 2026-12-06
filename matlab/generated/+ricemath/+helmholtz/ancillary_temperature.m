function result = ancillary_temperature(terms, t_crit, p_crit, t_min, p)
% ANCILLARY_TEMPERATURE C function rm_helmholtz_ancillary_temperature.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); p_crit (scalar, see docs/c-api.md); t_min (scalar, see docs/c-api.md); p (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.ancillary_temperature(terms, t_crit, p_crit, t_min, p)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_temperature', terms, t_crit, p_crit, t_min, p);
end
