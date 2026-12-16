function varargout = saturation_t_from_ancillary_f32(fluid, liquid, vapor, t)
% SATURATION_T_FROM_ANCILLARY_F32 C function rm_helmholtz_saturation_t_from_ancillary_f32.
%   Input: fluid (struct, see docs/c-api.md); liquid (array, see docs/c-api.md); vapor (array, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_t_from_ancillary_f32(fluid, liquid, vapor, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_t_from_ancillary_f32', fluid, liquid, vapor, t);
end
