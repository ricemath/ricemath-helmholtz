function varargout = ancillary_temperature_f32(terms, t_crit, p_crit, t_min, p)
% ANCILLARY_TEMPERATURE_F32 C function rm_helmholtz_ancillary_temperature_f32.
%   Input: terms (array, see docs/c-api.md); t_crit (scalar, see docs/c-api.md); p_crit (scalar, see docs/c-api.md); t_min (scalar, see docs/c-api.md); p (scalar, see docs/c-api.md). Output: single scalar.
%   [RESULT, ERR] = ricemath.helmholtz.ancillary_temperature_f32(terms, t_crit, p_crit, t_min, p)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('ancillary_temperature_f32', terms, t_crit, p_crit, t_min, p);
end
