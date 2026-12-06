function result = ancillary_pressure(terms, t_crit, p_crit, t)
% ANCILLARY_PRESSURE C function rm_helmholtz_ancillary_pressure.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); p_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.ancillary_pressure(terms, t_crit, p_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_pressure', terms, t_crit, p_crit, t);
end
