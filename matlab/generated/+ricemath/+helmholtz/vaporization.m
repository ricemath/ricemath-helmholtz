function varargout = vaporization(fluid, t, rho_l0, rho_v0)
% VAPORIZATION C function rm_helmholtz_vaporization.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); rho_v0 (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.vaporization(fluid, t, rho_l0, rho_v0)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('vaporization', fluid, t, rho_l0, rho_v0);
end
