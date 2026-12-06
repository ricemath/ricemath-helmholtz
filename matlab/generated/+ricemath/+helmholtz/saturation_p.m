function result = saturation_p(fluid, p, t0, rho_l0, vapor_start)
% SATURATION_P C function rm_helmholtz_saturation_p.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t0 (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); vapor_start (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.saturation_p(fluid, p, t0, rho_l0, vapor_start)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('saturation_p', fluid, p, t0, rho_l0, vapor_start);
end
