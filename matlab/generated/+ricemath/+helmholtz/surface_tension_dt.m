function result = surface_tension_dt(terms, t_crit, t)
% SURFACE_TENSION_DT C function rm_helmholtz_surface_tension_dt.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.surface_tension_dt(terms, t_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('surface_tension_dt', terms, t_crit, t);
end
