function varargout = density_pt(fluid, p, t, phase)
% DENSITY_PT C function rm_helmholtz_density_pt.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md); phase (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.density_pt(fluid, p, t, phase)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('density_pt', fluid, p, t, phase);
end
