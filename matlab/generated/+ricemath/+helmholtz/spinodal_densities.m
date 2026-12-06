function result = spinodal_densities(fluid, t)
% SPINODAL_DENSITIES C function rm_helmholtz_spinodal_densities.
%   Input: fluid (scalar struct with C header field names); t (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.spinodal_densities(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('spinodal_densities', fluid, t);
end
