function result = alphar(residual, delta, tau)
% ALPHAR C function rm_helmholtz_alphar.
%   Input: residual (scalar struct with C header field names); delta (real scalar); tau (real scalar). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.alphar(residual, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('alphar', residual, delta, tau);
end
