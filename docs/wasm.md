# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and 37 numbered functions | Implemented in `wasm/`; native tests compare f64 and f32 results with direct core calls. |
| 2: JavaScript wrapper | done: ES module, named members and hand-written declarations in `wasm/js/`. |
| 3: gate, type checks and fixture replay | Implemented: native fixture stream, declaration checks and Node replay. |
| 4: wrapper documentation and example | Reserved for a later part. |

Build from the checkout root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-helmholtz-wasm
```

The artifact is `target/wasm32-unknown-unknown/release/ricemath_helmholtz_wasm.wasm`.
It uses a plain C ABI, without wasm-bindgen or host imports. The module ships no
real-fluid data. Supply coefficients with appropriate provenance, as described
in [PLAN.md](../PLAN.md). Units and mathematical domains follow the Rust core
and [C library documentation](c-api.md).

## Module ABI

All argument and result values occupy little-endian IEEE 754 f64 slots in the
exported linear `memory`. Integer counts, exponents, phase codes and iteration
counts also occupy f64 slots and must be exact nonnegative integers on input.
The f32 call rounds floating inputs, including coefficients, to f32, computes
with the f32 core and widens results to f64. Integer inputs keep their values.

### Exports and call order

| Export | Parameters | Result |
|---|---|---|
| `rm_helmholtz_wasm_args` | `count: u32` | Argument address, or 0 for a count above 16,777,216. Resizes and zeroes the argument list. |
| `rm_helmholtz_wasm_call` | `function: u32` | `i32` status; evaluates in f64. |
| `rm_helmholtz_wasm_call_f32` | `function: u32` | `i32` status; evaluates in f32. |
| `rm_helmholtz_wasm_result_ptr` | none | Result address. |
| `rm_helmholtz_wasm_result_len` | none | Number of result f64 slots. |
| `rm_helmholtz_wasm_error_ptr` | none | Error detail address. |
| `rm_helmholtz_wasm_function_count` | none | 37. |
| `rm_helmholtz_wasm_function_name` | `function: u32` | NUL-terminated name address, or 0 for an unknown number. |
| `rm_helmholtz_wasm_status_name` | `status: i32` | NUL-terminated status name address. |
| `rm_helmholtz_wasm_version` | none | NUL-terminated core version address. |

1. Call `args(count)` and write exactly `count` f64 values at its returned address.
2. Call `call(function)` or `call_f32(function)`.
3. On success, read `result_len()` values from `result_ptr()`; on failure the
   result list is empty. Read the detail through `error_ptr()` when needed.

Addresses are u32 byte offsets. Obtain fresh views of `memory.buffer` after
exports that allocate, since memory growth invalidates earlier JavaScript
views. Copy results before the next call. Argument and result buffers and the
detail record belong to the module; do not free them. Calls share one state per
thread and must run sequentially. Name and version strings have static storage.

### Record layout

In the function table, a record expands inline into the following slots.
`X*` consumes all remaining slots as complete X records; `count(X), X...`
contains a record count followed by that many records. Counts describe records,
not scalar slots. A trailing incomplete record, leftover input, invalid count
or invalid phase is a bad call.

| Record | Slot order |
|---|---|
| `Ancillary` | `n, t` |
| `IdealPower` | `n, t` |
| `Planck` | `v, theta` (also used for sinh and cosh terms) |
| `Power` | `n, d, t, l, gamma` |
| `Gauss` | `n, d, t, eta, beta, gamma, epsilon` |
| `Nonanalytic` | `n, a, b, beta, big_a, big_b, big_c, big_d` |
| `DoubleExp` | `n, d, t, ld, gd, lt, gt` |
| `Ideal` | `a1, a2, c, power_count, planck_count`, then power records, then Planck records |
| `Residual` | `power_count, gauss_count, nonanalytic_count`, then Power, Gauss and Nonanalytic records |
| `Fluid` | `t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max`, then Ideal, then Residual |
| `Derivs` | `a, a_d, a_t, a_dd, a_dt, a_tt` |
| `State` | `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` |
| `Sat` | `p, rho_l, rho_v, iterations` |
| `SatP` | `t, rho_l, rho_v, iterations` |
| `Vaporization` | Sat, then `dh, ds, dp_dt` |
| `QualityFlash` | `t, p, rho_l, rho_v, rho, u, h, s` |
| `PxFlash` | `t, rho, quality` (quality is NaN for a single phase) |

Density input phase is 0 for liquid, 1 for vapor and 2 for stable. `flash_pt`
returns phase 0 for liquid, 1 for vapor and 2 for supercritical.
`flash_trho` returns tag 0 followed by State for a single phase, or tag 1
followed by quality and QualityFlash for two phases.

### Status codes

Status 0 means success. Status 100 (`RM_HELMHOLTZ_WASM_BAD_CALL`, name
`bad_call`) means an unknown function, malformed list, wrong count or an
argument list above the limit. Other statuses use the C library's encoding:
`kind + 256 * (argument_position + 1)` when a named argument is identified,
otherwise the kind alone. Positions are zero-based logical arguments in the
function table, counting an entire record or slice once and omitting its count.
Kinds are 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, and 6
`unknown_error`; status 0 has name `ok`. The detail field names the core field.

The detail is the C library's 208-byte record, shared by both precisions:

| Byte offset | Field | Type |
|---|---|---|
| 0 | code | i32 |
| 4 | set | u32 |
| 8, 16, 24 | expected, found, index | u64 each |
| 32, 40 | expected_value, found_value | f64 each |
| 48 | field | 32 NUL-terminated UTF-8 bytes |
| 80 | reason | 128 NUL-terminated UTF-8 bytes |

Presence bits in `set` are 1, 2, 4, 8 and 16 for the five numeric detail
fields in their listed order. Success clears the record. See the
[C detail contract](c-api.md#error-details) for text truncation and field meanings.

### Function numbers

Numbers 0–15 retain the C export order. Numbers 16–36 append functions in the
root Rust re-export order. These functions call the Rust core directly.
Scalar results below are one f64 slot; named result records expand as above.

| Number | Function | Argument list | Result list |
|---|---|---|---|
| 0 | alpha0 | Ideal, delta, tau | Derivs |
| 1 | alphar | Residual, delta, tau | Derivs |
| 2 | power_terms | delta, tau, Power* | Derivs |
| 3 | gauss_terms | delta, tau, Gauss* | Derivs |
| 4 | nonanalytic_terms | delta, tau, Nonanalytic* | Derivs |
| 5 | ancillary_pressure | t_crit, p_crit, t, Ancillary* | pressure |
| 6 | ancillary_liquid_density | t_crit, rho_crit, t, Ancillary* | density |
| 7 | ancillary_vapor_density | t_crit, rho_crit, t, Ancillary* | density |
| 8 | state | Fluid, t, rho | State |
| 9 | density_pt | Fluid, p, t, phase | density |
| 10 | flash_pt | Fluid, p, t | phase, rho, State |
| 11 | saturation_t | Fluid, t, rho_l0, vapor_start | Sat |
| 12 | saturation_p | Fluid, p, t0, rho_l0, vapor_start | SatP |
| 13 | virial_b | Fluid, t | B |
| 14 | virial_c | Fluid, t | C |
| 15 | boyle_temperature | Fluid, t_lo, t_hi | temperature |
| 16 | surface_tension | t_crit, t, Ancillary* | surface tension |
| 17 | surface_tension_dt | t_crit, t, Ancillary* | surface tension derivative |
| 18 | ancillary_pressure_dt | t_crit, p_crit, t, Ancillary* | pressure derivative |
| 19 | ancillary_liquid_density_dt | t_crit, rho_crit, t, Ancillary* | density derivative |
| 20 | ancillary_vapor_density_dt | t_crit, rho_crit, t, Ancillary* | density derivative |
| 21 | sinh_cosh_terms | tau, count(Planck), sinh records, cosh Planck* | Derivs |
| 22 | double_exp_terms | delta, tau, DoubleExp* | Derivs |
| 23 | spinodal_densities | Fluid, t | low density, high density |
| 24 | ancillary_temperature | t_crit, p_crit, t_min, p, Ancillary* | temperature |
| 25 | saturation_p_from_ancillary | Fluid, t_min, p, count(Ancillary), pressure records, count(Ancillary), liquid records, vapor Ancillary* | SatP |
| 26 | state_derived | Fluid, t, rho | kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic |
| 27 | vaporization | Fluid, t, rho_l0, rho_v0 | Vaporization |
| 28 | saturation_slopes | Fluid, t, liquid0, vapor0 | Vaporization, drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v |
| 29 | flash_ph | Fluid, p, h, t_lo, t_hi | PxFlash |
| 30 | flash_ps | Fluid, p, s, t_lo, t_hi | PxFlash |
| 31 | flash_tq | Fluid, t, quality, rho_l0, vapor_start | QualityFlash |
| 32 | flash_pq | Fluid, p, quality, t0, rho_l0, vapor_start | QualityFlash |
| 33 | flash_trho | Fluid, t, rho, rho_l0, vapor_start | tagged State or QualityFlash, as described above |
| 34 | virial_b_dt | Fluid, t | B derivative |
| 35 | joule_thomson_zero_density | Fluid, t | Joule–Thomson coefficient |
| 36 | joule_thomson_inversion_zero_density | Fluid, t_lo, t_hi | temperature |

## JavaScript wrapper

`wasm/js/helmholtz.js` exports `STATUS`, `HelmholtzError` and `load(source)`.
The private package `@ricemath/helmholtz` supports Node 22 and browsers without
dependencies. The caller supplies an `ArrayBuffer`, typed array (its byte offset
and length are respected), or compiled `WebAssembly.Module`. Loading does no I/O
and supplies no imports. The returned object has exactly `version`, `exports`,
`functionNames`, `f64` and `f32`. `exports` provides the raw Wasm exports.
Function numbers are discovered from the module's names, never hard-coded.

Each precision has `call(name, args)` for a flat ABI list; it returns a frozen
copy of the result slots. An unknown name throws status 100 without calling an
export. Named members take positional arguments in the function table's order.
Pass each record and term list as one flat array, `Float64Array` or `Float32Array`,
using the record layouts above. Empty term lists are `[]`. Named members insert
the counts for the `sinh` list and the pressure/liquid ancillary lists; embedded
counts inside Ideal, Residual and Fluid remain part of those records.

All members below exist in both precisions. Arguments follow the ABI table above.
`helmholtz.d.ts` lists every signature in `Functions` and exports result types
without adding runtime exports.

| Member | Module function |
|---|---|
| `alpha0` | `alpha0` |
| `alphar` | `alphar` |
| `powerTerms` | `power_terms` |
| `gaussTerms` | `gauss_terms` |
| `nonanalyticTerms` | `nonanalytic_terms` |
| `ancillaryPressure` | `ancillary_pressure` |
| `ancillaryLiquidDensity` | `ancillary_liquid_density` |
| `ancillaryVaporDensity` | `ancillary_vapor_density` |
| `state` | `state` |
| `densityPt` | `density_pt` |
| `flashPt` | `flash_pt` |
| `saturationT` | `saturation_t` |
| `saturationP` | `saturation_p` |
| `virialB` | `virial_b` |
| `virialC` | `virial_c` |
| `boyleTemperature` | `boyle_temperature` |
| `surfaceTension` | `surface_tension` |
| `surfaceTensionDt` | `surface_tension_dt` |
| `ancillaryPressureDt` | `ancillary_pressure_dt` |
| `ancillaryLiquidDensityDt` | `ancillary_liquid_density_dt` |
| `ancillaryVaporDensityDt` | `ancillary_vapor_density_dt` |
| `sinhCoshTerms` | `sinh_cosh_terms` |
| `doubleExpTerms` | `double_exp_terms` |
| `spinodalDensities` | `spinodal_densities` |
| `ancillaryTemperature` | `ancillary_temperature` |
| `saturationPFromAncillary` | `saturation_p_from_ancillary` |
| `stateDerived` | `state_derived` |
| `vaporization` | `vaporization` |
| `saturationSlopes` | `saturation_slopes` |
| `flashPh` | `flash_ph` |
| `flashPs` | `flash_ps` |
| `flashTq` | `flash_tq` |
| `flashPq` | `flash_pq` |
| `flashTrho` | `flash_trho` |
| `virialBDt` | `virial_b_dt` |
| `jouleThomsonZeroDensity` | `joule_thomson_zero_density` |
| `jouleThomsonInversionZeroDensity` | `joule_thomson_inversion_zero_density` |

Named members return a number for a scalar and frozen objects for structs, with
the Rust field names. Nested `state`, `sat`, `vap` and `flash` objects are also
frozen. `spinodalDensities` returns `{ low, high }`; `flashTrho` returns
`{ tag: 0, state }` or `{ tag: 1, quality, flash }`. Phase codes and NaN quality
follow the ABI above. Memory views are rebuilt after export calls and result
objects survive later calls and memory growth. Calls on one instance must be
sequential, including raw export calls.

`HelmholtzError extends Error` exposes `status` (the complete encoded C status),
`code` (the status name, such as `invalid_input`), `input` (the detail field),
and `reason` (the detail explanation). `STATUS` is frozen and contains the C
kinds `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`,
`UNKNOWN_ERROR`, plus `BAD_CALL: 100`. Compare `status & 255` for the C kind.

```js
import { load, HelmholtzError } from './wasm/js/helmholtz.js';
// Obtain bytes in the caller, e.g. readFile in Node or fetch in a browser.
const m = await load(bytes);
const d = m.f64.powerTerms(0.5, 1.2, []);
const sigma = m.f32.surfaceTension(1, 0.5, []);
console.log(d.a, sigma); // 0 0 (empty sums from the core)
try { m.f64.powerTerms(-1, 1, []); }
catch (error) {
  if (!(error instanceof HelmholtzError)) throw error;
  console.log(error.status, error.code, error.input); // 257 invalid_input delta
}
```

### Wrapper acceptance checks

After the build command above, run these assertions from the checkout root.
Given the built module, they verify two named core results, C errors in both
precisions, unknown names, exact declaration membership, and memory growth.

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, HelmholtzError } from './wasm/js/helmholtz.js';
const bytes = await readFile('target/wasm32-unknown-unknown/release/ricemath_helmholtz_wasm.wasm');
const m = await load(bytes);
assert.deepEqual(Object.keys(m), ['version', 'exports', 'functionNames', 'f64', 'f32']);
assert.equal(m.functionNames.length, 37);
for (const api of [m.f64, m.f32]) {
  assert.equal(api.powerTerms(0.5, 1.2, []).a, 0);
  assert.equal(api.surfaceTension(1, 0.5, []), 0);
  const terms = [1, 1, 0, 0, 0];
  assert.deepEqual(Object.values(api.powerTerms(0.5, 1.2, terms)),
    api.call('power_terms', [0.5, 1.2, ...terms]));
  assert.equal(api.surfaceTension(1, 0.5, [1, 1]), api.call('surface_tension', [1, 0.5, 1, 1])[0]);
  assert.throws(() => api.powerTerms(-1, 1, []), e =>
    e instanceof HelmholtzError && e.status === 257 &&
    e.code === 'invalid_input' && e.input === 'delta' && !!e.reason);
  assert.throws(() => api.call('missing', []), e =>
    e instanceof HelmholtzError && e.status === 100 && e.code === 'bad_call');
  assert.throws(() => api.call('power_terms', [1]), e => e.status === 100);
  assert.equal(api.sinhCoshTerms(1, [], []).a, 0);
}
const types = await readFile('wasm/js/helmholtz.d.ts', 'utf8');
const body = types.split('export interface Functions {')[1].split('\n}')[0];
const names = [...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]);
assert.deepEqual(names.sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f64), Object.keys(m.f32));
const saved = m.f64.powerTerms(0.5, 1.2, []);
const before = m.exports.memory.buffer;
m.f64.call('power_terms', Array(100_002).fill(1));
assert.notEqual(m.exports.memory.buffer, before);
assert(Object.isFrozen(saved));
assert.equal(saved.a, m.f64.powerTerms(0.5, 1.2, []).a);
assert.equal((await load(await WebAssembly.compile(bytes))).version, m.version);
const padded = new Uint8Array(bytes.length + 16); padded.set(bytes, 8);
assert.equal((await load(padded.subarray(8, -8))).version, m.version);
assert.equal((await load(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength))).version, m.version);
console.log('core:', m.f64.powerTerms(0.5, 1.2, []).a, m.f32.surfaceTension(1, 0.5, []));
console.log('PASS: errors, 38 declared members, source forms, memory growth');
JS
```

Given the checkout, `nice -n 10 tools/gate.sh` must exit 0 with final line
`GATE GREEN`. Gate integration and broader fixture replay remain part 3.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. With Node and `wasm32-unknown-unknown`
installed, the gate builds the release module into `target/wasm/helmholtz.wasm`.
`wasm/tests/check-types.mjs` checks runtime exports, declaration names, both
precision member lists, and the private dependency-free package.
`wasm/examples/fixture_results.rs` includes all 26 generated value tables and
reads their caller coefficients from `cases.tsv`, without `tests/common/`.
Each `R` row has tab-separated precision (53 or 24 mantissa bits), function
number, source/row identifier, comma-separated argument bits, result bits,
status and error field. Each value uses 16 hexadecimal digits; `-` means an
empty list or field. `END <count>` terminates the stream.
`wasm/tests/replay.mjs` rejects host imports, missing functions in either
precision, missing or incorrect counts, status or field differences, and any
result-bit difference, including NaNs. It prints at most 20 differences and
checks three named members against `call` in both precisions. Missing Node or
the target prints `SKIPPED:`. Fixtures remain unchanged.
