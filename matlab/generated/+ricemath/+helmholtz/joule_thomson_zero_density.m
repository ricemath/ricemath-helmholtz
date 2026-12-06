function result = joule_thomson_zero_density(fluid, t)
% JOULE_THOMSON_ZERO_DENSITY C function rm_helmholtz_joule_thomson_zero_density.
%   Input: fluid (scalar struct with C header field names); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.joule_thomson_zero_density(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('joule_thomson_zero_density', fluid, t);
end
