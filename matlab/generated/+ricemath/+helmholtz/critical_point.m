function varargout = critical_point(fluid, t0, rho0)
% CRITICAL_POINT C function rm_helmholtz_critical_point.
%   Input: fluid (struct, see docs/c-api.md); t0 (scalar, see docs/c-api.md); rho0 (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.critical_point(fluid, t0, rho0)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('critical_point', fluid, t0, rho0);
end
