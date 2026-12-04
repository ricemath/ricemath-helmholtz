function result = error_kind_name(code)
% ERROR_KIND_NAME C status code (dimensionless int32).
%   RESULT = ricemath.helmholtz.error_kind_name(code)
%   Input: C status code (dimensionless int32).
%   Output: C kind as int32, or text; code arrays retain their shape.
%   Errors: ricemath:helmholtz:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('error_kind_name', code);
end
