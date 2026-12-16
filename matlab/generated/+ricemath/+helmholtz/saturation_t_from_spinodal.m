function varargout = saturation_t_from_spinodal(fluid, t)
% SATURATION_T_FROM_SPINODAL C function rm_helmholtz_saturation_t_from_spinodal.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_t_from_spinodal(fluid, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_t_from_spinodal', fluid, t);
end
