function result = version()
% VERSION Library version string.
%   RESULT = ricemath.helmholtz.version()
%   Input: none.
%   Output: C kind as int32, or text; code arrays retain their shape.
%   Errors: ricemath:helmholtz:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('version');
end
