function result = vaporization_f32(fluid, t, rho_l0, rho_v0)
% VAPORIZATION_F32 C function rm_helmholtz_vaporization_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); rho_v0 (scalar, see docs/c-api.md). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.vaporization_f32(fluid, t, rho_l0, rho_v0)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('vaporization_f32', fluid, t, rho_l0, rho_v0);
end
