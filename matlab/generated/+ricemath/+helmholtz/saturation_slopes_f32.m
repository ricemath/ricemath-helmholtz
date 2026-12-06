function varargout = saturation_slopes_f32(fluid, t, liquid0, vapor0)
% SATURATION_SLOPES_F32 C function rm_helmholtz_saturation_slopes_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); liquid0 (scalar, see docs/c-api.md); vapor0 (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_slopes_f32(fluid, t, liquid0, vapor0)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_slopes_f32', fluid, t, liquid0, vapor0);
end
