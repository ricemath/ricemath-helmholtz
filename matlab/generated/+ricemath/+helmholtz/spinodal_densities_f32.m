function varargout = spinodal_densities_f32(fluid, t)
% SPINODAL_DENSITIES_F32 C function rm_helmholtz_spinodal_densities_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.spinodal_densities_f32(fluid, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('spinodal_densities_f32', fluid, t);
end
