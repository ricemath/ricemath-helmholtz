function result = virial_b(fluid, t)
% VIRIAL_B C function rm_helmholtz_virial_b.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.virial_b(fluid, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('virial_b', fluid, t);
end
