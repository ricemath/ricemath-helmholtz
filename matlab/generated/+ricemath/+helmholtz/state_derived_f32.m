function result = state_derived_f32(fluid, t, rho)
% STATE_DERIVED_F32 C function rm_helmholtz_state_derived_f32.
%   Input: fluid (scalar struct with C header field names); t (real scalar); rho (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.state_derived_f32(fluid, t, rho)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('state_derived_f32', fluid, t, rho);
end
