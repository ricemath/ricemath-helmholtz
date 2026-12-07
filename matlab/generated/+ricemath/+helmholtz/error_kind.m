function varargout = error_kind(code)
% ERROR_KIND C status code (dimensionless int32).
%   Input: C status code (dimensionless int32).
%   Output: int32 array of low-byte kinds, with the input shape.
%   [RESULT, ERR] = ricemath.helmholtz.error_kind(code)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('error_kind', code);
end
