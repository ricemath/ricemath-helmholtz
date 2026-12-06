function result = flash_pq_f32(fluid, p, quality, t0, rho_l0, vapor_start)
% FLASH_PQ_F32 C function rm_helmholtz_flash_pq_f32.
%   Input: fluid (scalar struct with C header field names); p (real scalar); quality (real scalar); t0 (real scalar); rho_l0 (real scalar); vapor_start (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.flash_pq_f32(fluid, p, quality, t0, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_pq_f32', fluid, p, quality, t0, rho_l0, vapor_start);
end
