function result = boyle_temperature(fluid, t_lo, t_hi)
% BOYLE_TEMPERATURE C function rm_helmholtz_boyle_temperature.
%   Input: fluid (struct, see docs/c-api.md); t_lo (scalar, see docs/c-api.md); t_hi (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.boyle_temperature(fluid, t_lo, t_hi)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('boyle_temperature', fluid, t_lo, t_hi);
end
