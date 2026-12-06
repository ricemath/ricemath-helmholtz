function result = joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)
% JOULE_THOMSON_INVERSION_ZERO_DENSITY C function rm_helmholtz_joule_thomson_inversion_zero_density.
%   Input: fluid (scalar struct with C header field names); t_lo (real scalar); t_hi (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.joule_thomson_inversion_zero_density(fluid, t_lo, t_hi)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('joule_thomson_inversion_zero_density', fluid, t_lo, t_hi);
end
