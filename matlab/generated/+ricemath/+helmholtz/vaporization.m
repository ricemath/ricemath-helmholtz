function result = vaporization(fluid, t, rho_l0, rho_v0)
% VAPORIZATION C function rm_helmholtz_vaporization.
%   Input: fluid (scalar struct with C header field names); t (real scalar); rho_l0 (real scalar); rho_v0 (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.vaporization(fluid, t, rho_l0, rho_v0)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('vaporization', fluid, t, rho_l0, rho_v0);
end
