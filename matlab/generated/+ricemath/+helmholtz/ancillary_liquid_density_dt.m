function varargout = ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)
% ANCILLARY_LIQUID_DENSITY_DT C function rm_helmholtz_ancillary_liquid_density_dt.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); rho_crit (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('ancillary_liquid_density_dt', terms, t_crit, rho_crit, t);
end
