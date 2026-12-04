function result = error_kind(code)
% ERROR_KIND C status code (dimensionless int32).
%   RESULT = ricemath.helmholtz.error_kind(code)
%   Input: C status code (dimensionless int32).
%   Output: C kind as int32, or text; code arrays retain their shape.
%   Errors: ricemath:helmholtz:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('error_kind', code);
end
