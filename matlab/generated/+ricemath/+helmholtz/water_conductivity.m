function varargout = water_conductivity(t, rho)
% WATER_CONDUCTIVITY C function rm_helmholtz_water_conductivity.
%   Input: t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.water_conductivity(t, rho)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('water_conductivity', t, rho);
end
