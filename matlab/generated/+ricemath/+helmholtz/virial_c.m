function result = virial_c(fluid, t)
% VIRIAL_C C function rm_helmholtz_virial_c.
%   Input: fluid (scalar struct with C header field names); t (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.virial_c(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('virial_c', fluid, t);
end
