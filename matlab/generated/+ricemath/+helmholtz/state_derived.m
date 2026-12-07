function varargout = state_derived(fluid, t, rho)
% STATE_DERIVED C function rm_helmholtz_state_derived.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.state_derived(fluid, t, rho)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('state_derived', fluid, t, rho);
end
