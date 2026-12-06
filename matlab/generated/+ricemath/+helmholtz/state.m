function result = state(fluid, t, rho)
% STATE C function rm_helmholtz_state.
%   Input: fluid (scalar struct with C header field names); t (real scalar); rho (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.state(fluid, t, rho)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('state', fluid, t, rho);
end
