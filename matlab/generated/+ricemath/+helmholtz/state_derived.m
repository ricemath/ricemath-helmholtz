function result = state_derived(fluid, t, rho)
% STATE_DERIVED C function rm_helmholtz_state_derived.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.state_derived(fluid, t, rho)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('state_derived', fluid, t, rho);
end
