function result = error_kind_name(code)
% ERROR_KIND_NAME C status code (dimensionless int32).
%   RESULT = ricemath.helmholtz.error_kind_name(code)
%   Input: C status code (dimensionless int32).
%   Output: character row for a scalar; cell array with the input shape otherwise.
%   Errors: ricemath:helmholtz:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('error_kind_name', code);
end
