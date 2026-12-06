function result = alpha0(ideal, delta, tau)
% ALPHA0 C function rm_helmholtz_alpha0.
%   Input: ideal (struct, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.alpha0(ideal, delta, tau)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('alpha0', ideal, delta, tau);
end
