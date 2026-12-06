function result = spinodal_densities(fluid, t)
% SPINODAL_DENSITIES C function rm_helmholtz_spinodal_densities.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.spinodal_densities(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('spinodal_densities', fluid, t);
end
