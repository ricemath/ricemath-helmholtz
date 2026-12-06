function result = sinh_cosh_terms_f32(sinh, cosh, tau)
% SINH_COSH_TERMS_F32 C function rm_helmholtz_sinh_cosh_terms_f32.
%   Input: sinh (N-by-2 real matrix, N <= 64, columns v, theta); cosh (N-by-2 real matrix, N <= 64, columns v, theta); tau (real scalar). Output: single column in C header field order.
%   RESULT = ricemath.helmholtz.sinh_cosh_terms_f32(sinh, cosh, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('sinh_cosh_terms_f32', sinh, cosh, tau);
end
