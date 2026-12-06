function result = surface_tension_dt(terms, t_crit, t)
% SURFACE_TENSION_DT C function rm_helmholtz_surface_tension_dt.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.surface_tension_dt(terms, t_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('surface_tension_dt', terms, t_crit, t);
end
