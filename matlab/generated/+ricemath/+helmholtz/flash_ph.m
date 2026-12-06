function varargout = flash_ph(fluid, p, h, t_lo, t_hi)
% FLASH_PH C function rm_helmholtz_flash_ph.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); h (scalar, see docs/c-api.md); t_lo (scalar, see docs/c-api.md); t_hi (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.flash_ph(fluid, p, h, t_lo, t_hi)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('flash_ph', fluid, p, h, t_lo, t_hi);
end
