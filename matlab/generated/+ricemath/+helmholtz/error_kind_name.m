function varargout = error_kind_name(code)
% ERROR_KIND_NAME C status code (dimensionless int32).
%   Input: C status code (dimensionless int32).
%   Output: character row for a scalar; cell array with the input shape otherwise.
%   [RESULT, ERR] = ricemath.helmholtz.error_kind_name(code)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('error_kind_name', code);
end
