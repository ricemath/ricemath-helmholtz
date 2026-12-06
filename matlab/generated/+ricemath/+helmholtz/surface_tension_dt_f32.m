function varargout = surface_tension_dt_f32(terms, t_crit, t)
% SURFACE_TENSION_DT_F32 C function rm_helmholtz_surface_tension_dt_f32.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.surface_tension_dt_f32(terms, t_crit, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('surface_tension_dt_f32', terms, t_crit, t);
end
