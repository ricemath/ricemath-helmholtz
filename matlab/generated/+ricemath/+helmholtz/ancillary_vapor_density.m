function result = ancillary_vapor_density(terms, t_crit, rho_crit, t)
% ANCILLARY_VAPOR_DENSITY C function rm_helmholtz_ancillary_vapor_density.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); rho_crit (real scalar); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.ancillary_vapor_density(terms, t_crit, rho_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_vapor_density', terms, t_crit, rho_crit, t);
end
