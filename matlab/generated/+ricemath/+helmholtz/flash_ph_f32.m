function result = flash_ph_f32(fluid, p, h, t_lo, t_hi)
% FLASH_PH_F32 C function rm_helmholtz_flash_ph_f32.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); h (scalar, see docs/c-api.md); t_lo (scalar, see docs/c-api.md); t_hi (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.flash_ph_f32(fluid, p, h, t_lo, t_hi)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_ph_f32', fluid, p, h, t_lo, t_hi);
end
