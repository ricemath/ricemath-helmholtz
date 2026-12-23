function varargout = melting_range_f32(ice)
% MELTING_RANGE_F32 C function rm_helmholtz_melting_range_f32.
%   Input: ice (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.melting_range_f32(ice)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('melting_range_f32', ice);
end
