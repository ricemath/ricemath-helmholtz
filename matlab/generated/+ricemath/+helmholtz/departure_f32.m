function varargout = departure_f32(x, pairs, delta, tau)
% DEPARTURE_F32 C function rm_helmholtz_departure_f32.
%   Input: x (vec, see docs/c-api.md); pairs (cells, see docs/c-api.md); delta (scalar, see docs/c-api.md); tau (scalar, see docs/c-api.md). Output: struct with fields dx, out.
%   [RESULT, ERR] = ricemath.helmholtz.departure_f32(x, pairs, delta, tau)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('departure_f32', x, pairs, delta, tau);
end
