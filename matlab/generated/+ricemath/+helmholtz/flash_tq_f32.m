function varargout = flash_tq_f32(fluid, t, quality, rho_l0, vapor_start)
% FLASH_TQ_F32 C function rm_helmholtz_flash_tq_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); quality (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); vapor_start (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.flash_tq_f32(fluid, t, quality, rho_l0, vapor_start)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('flash_tq_f32', fluid, t, quality, rho_l0, vapor_start);
end
