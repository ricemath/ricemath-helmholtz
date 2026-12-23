function varargout = water_viscosity_enhanced_f32(t, rho, drho_dp, drho_dp_ref)
% WATER_VISCOSITY_ENHANCED_F32 C function rm_helmholtz_water_viscosity_enhanced_f32.
%   Input: t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md); drho_dp (scalar, see docs/c-api.md); drho_dp_ref (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.water_viscosity_enhanced_f32(t, rho, drho_dp, drho_dp_ref)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('water_viscosity_enhanced_f32', t, rho, drho_dp, drho_dp_ref);
end
