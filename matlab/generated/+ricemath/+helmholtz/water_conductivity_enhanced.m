function varargout = water_conductivity_enhanced(t, rho, critical)
% WATER_CONDUCTIVITY_ENHANCED C function rm_helmholtz_water_conductivity_enhanced.
%   Input: t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md); critical (struct, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.water_conductivity_enhanced(t, rho, critical)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('water_conductivity_enhanced', t, rho, critical);
end
