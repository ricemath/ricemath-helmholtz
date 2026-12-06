function result = error_kind(code)
% ERROR_KIND C status code (dimensionless int32).
%   Input: C status code (dimensionless int32).
%   Output: int32 array of low-byte kinds, with the input shape.
%   RESULT = ricemath.helmholtz.error_kind(code)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('error_kind', code);
end
