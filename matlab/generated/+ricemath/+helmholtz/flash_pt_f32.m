function varargout = flash_pt_f32(fluid, p, t)
% FLASH_PT_F32 C function rm_helmholtz_flash_pt_f32.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.flash_pt_f32(fluid, p, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('flash_pt_f32', fluid, p, t);
end
