function result = flash_pt_f32(fluid, p, t)
% FLASH_PT_F32 C function rm_helmholtz_flash_pt_f32.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.flash_pt_f32(fluid, p, t)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_pt_f32', fluid, p, t);
end
