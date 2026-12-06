function result = surface_tension_dt_f32(terms, t_crit, t)
% SURFACE_TENSION_DT_F32 C function rm_helmholtz_surface_tension_dt_f32.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); t (real scalar). Output: single scalar.
%   RESULT = ricemath.helmholtz.surface_tension_dt_f32(terms, t_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('surface_tension_dt_f32', terms, t_crit, t);
end
