function varargout = version()
% VERSION Library version string.
%   Input: none.
%   Output: character row containing the library version.
%   [RESULT, ERR] = ricemath.helmholtz.version()
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('version');
end
