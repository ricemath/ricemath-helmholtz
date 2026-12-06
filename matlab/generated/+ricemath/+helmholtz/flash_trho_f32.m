function result = flash_trho_f32(fluid, t, rho, rho_l0, vapor_start)
% FLASH_TRHO_F32 C function rm_helmholtz_flash_trho_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); vapor_start (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.flash_trho_f32(fluid, t, rho, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_trho_f32', fluid, t, rho, rho_l0, vapor_start);
end
