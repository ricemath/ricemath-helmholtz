function varargout = vaporization_f32(fluid, t, rho_l0, rho_v0)
% VAPORIZATION_F32 C function rm_helmholtz_vaporization_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); rho_v0 (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.vaporization_f32(fluid, t, rho_l0, rho_v0)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('vaporization_f32', fluid, t, rho_l0, rho_v0);
end
