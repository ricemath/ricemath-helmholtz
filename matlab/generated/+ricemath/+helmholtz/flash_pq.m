function result = flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)
% FLASH_PQ C function rm_helmholtz_flash_pq.
%   Input: fluid (scalar struct with C header field names); p (real scalar); quality (real scalar); t0 (real scalar); rho_l0 (real scalar); vapor_start (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.flash_pq(fluid, p, quality, t0, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('flash_pq', fluid, p, quality, t0, rho_l0, vapor_start);
end
