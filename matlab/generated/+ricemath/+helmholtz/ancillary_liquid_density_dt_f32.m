function result = ancillary_liquid_density_dt_f32(terms, t_crit, rho_crit, t)
% ANCILLARY_LIQUID_DENSITY_DT_F32 C function rm_helmholtz_ancillary_liquid_density_dt_f32.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); rho_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   RESULT = ricemath.helmholtz.ancillary_liquid_density_dt_f32(terms, t_crit, rho_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_liquid_density_dt_f32', terms, t_crit, rho_crit, t);
end
