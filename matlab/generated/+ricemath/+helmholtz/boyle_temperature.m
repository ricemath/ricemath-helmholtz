function varargout = boyle_temperature(fluid, t_lo, t_hi)
% BOYLE_TEMPERATURE C function rm_helmholtz_boyle_temperature.
%   Input: fluid (struct, see docs/c-api.md); t_lo (scalar, see docs/c-api.md); t_hi (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.boyle_temperature(fluid, t_lo, t_hi)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('boyle_temperature', fluid, t_lo, t_hi);
end
