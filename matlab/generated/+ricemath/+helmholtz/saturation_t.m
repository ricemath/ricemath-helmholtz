function result = saturation_t(fluid, t, rho_l0, vapor_start)
% SATURATION_T C function rm_helmholtz_saturation_t.
%   Input: fluid (scalar struct with C header field names); t (real scalar); rho_l0 (real scalar); vapor_start (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.saturation_t(fluid, t, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('saturation_t', fluid, t, rho_l0, vapor_start);
end
