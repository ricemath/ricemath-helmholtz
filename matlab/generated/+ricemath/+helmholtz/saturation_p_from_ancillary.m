function varargout = saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p)
% SATURATION_P_FROM_ANCILLARY C function rm_helmholtz_saturation_p_from_ancillary.
%   Input: fluid (struct, see docs/c-api.md); pressure (array, see docs/c-api.md); liquid (array, see docs/c-api.md); vapor (array, see docs/c-api.md); t_min (scalar, see docs/c-api.md); p (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.saturation_p_from_ancillary(fluid, pressure, liquid, vapor, t_min, p)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('saturation_p_from_ancillary', fluid, pressure, liquid, vapor, t_min, p);
end
