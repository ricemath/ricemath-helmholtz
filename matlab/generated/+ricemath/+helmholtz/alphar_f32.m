function result = alphar_f32(residual, delta, tau)
% ALPHAR_F32 C function rm_helmholtz_alphar_f32.
%   Input: residual (scalar struct with C header field names); delta (real scalar); tau (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.alphar_f32(residual, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('alphar_f32', residual, delta, tau);
end
