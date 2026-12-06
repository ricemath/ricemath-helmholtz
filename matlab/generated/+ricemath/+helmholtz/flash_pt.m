function varargout = flash_pt(fluid, p, t)
% FLASH_PT C function rm_helmholtz_flash_pt.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double column.
%   [RESULT, ERR] = ricemath.helmholtz.flash_pt(fluid, p, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('flash_pt', fluid, p, t);
end
