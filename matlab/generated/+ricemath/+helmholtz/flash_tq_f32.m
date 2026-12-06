function result = flash_tq_f32(fluid, t, quality, rho_l0, vapor_start)
% FLASH_TQ_F32 C function rm_helmholtz_flash_tq_f32.
%   Input: fluid (scalar struct with C header field names); t (real scalar); quality (real scalar); rho_l0 (real scalar); vapor_start (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.flash_tq_f32(fluid, t, quality, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_tq_f32', fluid, t, quality, rho_l0, vapor_start);
end
