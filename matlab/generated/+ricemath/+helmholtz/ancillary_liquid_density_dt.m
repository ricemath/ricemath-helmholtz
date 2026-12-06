function result = ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)
% ANCILLARY_LIQUID_DENSITY_DT C function rm_helmholtz_ancillary_liquid_density_dt.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); rho_crit (real scalar); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.ancillary_liquid_density_dt(terms, t_crit, rho_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_liquid_density_dt', terms, t_crit, rho_crit, t);
end
