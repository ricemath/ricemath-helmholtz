function varargout = sublimation_pressure(t)
% SUBLIMATION_PRESSURE C function rm_helmholtz_sublimation_pressure.
%   Input: t (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.sublimation_pressure(t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('sublimation_pressure', t);
end
