function result = version()
% VERSION Library version string.
%   Input: none.
%   Output: character row containing the library version.
%   RESULT = ricemath.helmholtz.version()
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('version');
end
