function varargout = melting_range(ice)
% MELTING_RANGE C function rm_helmholtz_melting_range.
%   Input: ice (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.melting_range(ice)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('melting_range', ice);
end
