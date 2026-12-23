function varargout = melting_pressure_f32(ice, t)
% MELTING_PRESSURE_F32 C function rm_helmholtz_melting_pressure_f32.
%   Input: ice (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.melting_pressure_f32(ice, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('melting_pressure_f32', ice, t);
end
