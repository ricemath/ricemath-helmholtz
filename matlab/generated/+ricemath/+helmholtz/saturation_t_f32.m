function varargout = saturation_t_f32(fluid, t, rho_l0, vapor_start)
% SATURATION_T_F32 C function rm_helmholtz_saturation_t_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); vapor_start (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_t_f32(fluid, t, rho_l0, vapor_start)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_t_f32', fluid, t, rho_l0, vapor_start);
end
