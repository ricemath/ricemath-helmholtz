function varargout = sublimation_pressure_f32(t)
% SUBLIMATION_PRESSURE_F32 C function rm_helmholtz_sublimation_pressure_f32.
%   Input: t (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.sublimation_pressure_f32(t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('sublimation_pressure_f32', t);
end
