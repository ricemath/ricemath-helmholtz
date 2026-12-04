function result = version()
% VERSION Library version string.
%   RESULT = ricemath.helmholtz.version()
%   Input: none.
%   Output: character row containing the library version.
%   Errors: ricemath:helmholtz:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('version');
end
