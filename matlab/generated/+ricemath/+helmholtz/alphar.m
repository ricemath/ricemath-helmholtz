function varargout = alphar(residual, delta, tau)
% ALPHAR C function rm_helmholtz_alphar.
%   Input: residual (struct, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.alphar(residual, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('alphar', residual, delta, tau);
end
