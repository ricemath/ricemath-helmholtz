function varargout = mixture_alpha(x, components, reducing, delta, tau)
% MIXTURE_ALPHA C function rm_helmholtz_mixture_alpha.
%   Input: x (vec, see docs/c-api.md); components (shared, see docs/c-api.md); reducing (struct, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: struct with fields ideal_dx, residual_dx, out.
%   [RESULT, ERR] = ricemath.helmholtz.mixture_alpha(x, components, reducing, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('mixture_alpha', x, components, reducing, delta, tau);
end
