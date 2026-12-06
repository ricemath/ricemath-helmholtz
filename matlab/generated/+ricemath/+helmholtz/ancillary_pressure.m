function result = ancillary_pressure(terms, t_crit, p_crit, t)
% ANCILLARY_PRESSURE C function rm_helmholtz_ancillary_pressure.
%   Input: terms (N-by-2 real matrix, N <= 64, columns n, t); t_crit (real scalar); p_crit (real scalar); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.ancillary_pressure(terms, t_crit, p_crit, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('ancillary_pressure', terms, t_crit, p_crit, t);
end
