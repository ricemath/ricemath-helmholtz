function varargout = water_conductivity_enhanced_f32(t, rho, critical)
% WATER_CONDUCTIVITY_ENHANCED_F32 C function rm_helmholtz_water_conductivity_enhanced_f32.
%   Input: t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md); critical (struct, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.water_conductivity_enhanced_f32(t, rho, critical)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('water_conductivity_enhanced_f32', t, rho, critical);
end
