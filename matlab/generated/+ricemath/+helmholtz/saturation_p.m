function varargout = saturation_p(fluid, p, t0, rho_l0, vapor_start)
% SATURATION_P C function rm_helmholtz_saturation_p.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t0 (scalar, see docs/c-api.md); rho_l0 (scalar, see docs/c-api.md); vapor_start (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_p(fluid, p, t0, rho_l0, vapor_start)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_p', fluid, p, t0, rho_l0, vapor_start);
end
