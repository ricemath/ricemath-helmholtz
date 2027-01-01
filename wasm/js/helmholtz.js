// @generated regions: tools/gen_wasm_number_forms.py; edit plain bindings outside marked regions.
/** Plain Wasm bindings. Records and term lists use the slot layout in docs/wasm.md. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });

/** A returned C status, its name, and the core error detail text. */
export class HelmholtzError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'HelmholtzError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @param {string} reason @returns {never} */
function badCall(reason) { throw new HelmholtzError(STATUS.BAD_CALL, 'bad_call', '', reason); }
/** @typedef {number | ReadonlyArray<number> | Float64Array | Float32Array |
 *   ReadonlyArray<ReadonlyArray<number> | Float64Array | Float32Array>} Argument */
/** @typedef {ReadonlyArray<string | readonly [string, Schema]>} Schema */
/** @typedef {Readonly<{[field: string]: number | Result}>} Result */
const derivs = ['a', 'a_d', 'a_t', 'a_dd', 'a_dt', 'a_tt'];
const state = 'p z u h s a g cv cp w dp_drho dp_dt ln_phi'.split(' ');
const sat = ['p', 'rho_l', 'rho_v', 'iterations'];
const satP = ['t', 'rho_l', 'rho_v', 'iterations'];
/** @type {Schema} */
const vap = [['sat', sat], 'dh', 'ds', 'dp_dt'];
const quality = 't p rho_l rho_v rho u h s'.split(' ');
/** Member, exported name, logical argument names, result schema (null means scalar). */
/** @type {ReadonlyArray<readonly [string, string, string, Schema | null]>} */
const members = [
  ['alpha0', 'alpha0', 'ideal delta tau', derivs],
  ['alphar', 'alphar', 'res delta tau', derivs],
  ['powerTerms', 'power_terms', 'delta tau terms', derivs],
  ['gaussTerms', 'gauss_terms', 'delta tau terms', derivs],
  ['nonanalyticTerms', 'nonanalytic_terms', 'delta tau terms', derivs],
  ['ancillaryPressure', 'ancillary_pressure', 't_crit p_crit t terms', null],
  ['ancillaryLiquidDensity', 'ancillary_liquid_density', 't_crit rho_crit t terms', null],
  ['ancillaryVaporDensity', 'ancillary_vapor_density', 't_crit rho_crit t terms', null],
  ['state', 'state', 'fluid t rho', state],
  ['densityPt', 'density_pt', 'fluid p t phase', null],
  ['flashPt', 'flash_pt', 'fluid p t', ['phase', 'rho', ['state', state]]],
  ['saturationT', 'saturation_t', 'fluid t rho_l0 vapor_start', sat],
  ['saturationP', 'saturation_p', 'fluid p t0 rho_l0 vapor_start', satP],
  ['virialB', 'virial_b', 'fluid t', null],
  ['virialC', 'virial_c', 'fluid t', null],
  ['boyleTemperature', 'boyle_temperature', 'fluid t_lo t_hi', null],
  ['surfaceTension', 'surface_tension', 't_crit t terms', null],
  ['surfaceTensionDt', 'surface_tension_dt', 't_crit t terms', null],
  ['ancillaryPressureDt', 'ancillary_pressure_dt', 't_crit p_crit t terms', null],
  ['ancillaryLiquidDensityDt', 'ancillary_liquid_density_dt', 't_crit rho_crit t terms', null],
  ['ancillaryVaporDensityDt', 'ancillary_vapor_density_dt', 't_crit rho_crit t terms', null],
  ['sinhCoshTerms', 'sinh_cosh_terms', 'tau sinh cosh', derivs],
  ['doubleExpTerms', 'double_exp_terms', 'delta tau terms', derivs],
  ['spinodalDensities', 'spinodal_densities', 'fluid t', ['low', 'high']],
  ['ancillaryTemperature', 'ancillary_temperature', 't_crit p_crit t_min p terms', null],
  ['saturationPFromAncillary', 'saturation_p_from_ancillary', 'fluid t_min p pressure liquid vapor', satP],
  ['stateDerived', 'state_derived', 'fluid t rho', 'kappa_t alpha_p mu_jt kappa_s gamma kappa_isentropic'.split(' ')],
  ['vaporization', 'vaporization', 'fluid t rho_l0 rho_v0', vap],
  ['saturationSlopes', 'saturation_slopes', 'fluid t liquid0 vapor0',
    [['vap', vap], ...'drho_l_dt drho_v_dt dh_l_dt dh_v_dt c_sat_l c_sat_v'.split(' ')]],
  ['flashPh', 'flash_ph', 'fluid p h t_lo t_hi', ['t', 'rho', 'quality']],
  ['flashPs', 'flash_ps', 'fluid p s t_lo t_hi', ['t', 'rho', 'quality']],
  ['flashTq', 'flash_tq', 'fluid t quality rho_l0 vapor_start', quality],
  ['flashPq', 'flash_pq', 'fluid p quality t0 rho_l0 vapor_start', quality],
  ['flashTrho', 'flash_trho', 'fluid t rho rho_l0 vapor_start', []],
  ['virialBDt', 'virial_b_dt', 'fluid t', null],
  ['jouleThomsonZeroDensity', 'joule_thomson_zero_density', 'fluid t', null],
  ['jouleThomsonInversionZeroDensity', 'joule_thomson_inversion_zero_density', 'fluid t_lo t_hi', null],
  ['criticalPoint', 'critical_point', 'fluid t0 rho0', ['t', 'rho', 'p', 'iterations']],
  ['saturationTFromAncillary', 'saturation_t_from_ancillary', 'fluid t liquid vapor', sat],
  ['saturationTFromSpinodal', 'saturation_t_from_spinodal', 'fluid t', sat],
  ['reducingGerg', 'reducing_gerg', 'x pure pairs', []],
  ['reducingLj', 'reducing_lj', 'x pure ljPairs', []],
  ['mixtureAlpha', 'mixture_alpha', 'x components t_r rho_r delta tau', []],
  ['departure', 'departure', 'x departurePairs delta tau', []],
  ['mixtureAlphaDeparture', 'mixture_alpha_departure', 'x components t_r rho_r departurePairs delta tau', []],
  ['waterViscosity', 'water_viscosity', 't rho', null],
  ['waterViscosityEnhanced', 'water_viscosity_enhanced', 't rho drho_dp drho_dp_ref', null],
  ['waterConductivity', 'water_conductivity', 't rho', null],
  ['waterConductivityEnhanced', 'water_conductivity_enhanced', 't rho cp cv viscosity drho_dp drho_dp_ref', null],
  ['meltingPressure', 'melting_pressure', 'ice t', null],
  ['meltingRange', 'melting_range', 'ice', ['lo', 'hi']],
  ['sublimationPressure', 'sublimation_pressure', 't', null],
];
/** Slots per record of the counted lists of the mixture functions.
 * @type {Readonly<{[name: string]: number}>}
 */
/** Exported names that also take a measured temperature; only `t` carries a deviation. */
const measured = new Set(['ancillary_pressure', 'ancillary_liquid_density', 'ancillary_vapor_density',
  'surface_tension', 'surface_tension_dt', 'ancillary_pressure_dt', 'ancillary_liquid_density_dt',
  'ancillary_vapor_density_dt', 'water_viscosity', 'water_viscosity_enhanced', 'water_conductivity',
  'water_conductivity_enhanced', 'melting_pressure', 'sublimation_pressure']);
/** @type {{[status: number]: string}} */
const UNCERTAIN_STATUS = { 7: 'bad_std_dev', 8: 'bad_correlation', 9: 'unavailable' };
/** A `{ value, stdDev }` record: a plain object with no other key. @param {any} x */
const isRecord = (x) => typeof x === 'object' && x !== null && !Array.isArray(x) && !ArrayBuffer.isView(x) &&
  Object.getPrototypeOf(x) === Object.prototype && Object.keys(x).length === 2 && 'value' in x && 'stdDev' in x;
/** A RiceMath Uncertain object carries correlations that a plain record cannot. @param {any} x */
const isUncertainObject = (x) => typeof x === 'object' && x !== null && !Array.isArray(x) &&
  !ArrayBuffer.isView(x) && !isRecord(x) &&
  (x.constructor?.name === 'Uncertain' || 'correlation' in x || 'correlations' in x || 'stdDev' in x);
/** @type {Readonly<Record<string, number>>} */
const widths = { x: 1, pure: 2, pairs: 4, ljPairs: 2 };

/** Read the helmholtz.wasm file packaged next to this file: node:fs in Node, fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL('helmholtz.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: browsers and bundlers never resolve the Node modules.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    /** @type {{readFile: (path: string) => Promise<Uint8Array<ArrayBuffer>>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath: (url: URL) => string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes or a compiled module without imports. With no argument, read the packaged
 * helmholtz.wasm file next to this file; the module itself does no I/O and no network access.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  const module = source instanceof WebAssembly.Module ? source :
    await WebAssembly.compile(source === undefined ? await packagedBytes() : /** @type {BufferSource} */ (source));
  const { exports } = await WebAssembly.instantiate(module, {});
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const invoke = (name, ...args) => /** @type {(...args: number[]) => number} */
    (exports[`rm_helmholtz_wasm_${name}`])(...args);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [limit] */
  const text = (address, limit) => {
    const bytes = new Uint8Array(memory.buffer, address, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const functionNames = Object.freeze(Array.from({ length: invoke('function_count') },
    (_, k) => text(invoke('function_name', k))));
  /** @param {string} precision */
  const functions = (precision) => {
    /** Copy an ABI result list; unknown names never call an export.
     * @param {string} name @param {ArrayLike<number>} args @returns {ReadonlyArray<number>}
     */
    const call = (name, args) => {
      const k = functionNames.indexOf(name);
      if (k < 0) return badCall(`unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16_777_216)
        return badCall('invalid argument list length');
      // Copy first: a caller may supply a view of this module's memory.
      const input = Array.from(args);
      const address = invoke('args', input.length);
      if (!address) return badCall('argument allocation rejected');
      const view = new DataView(memory.buffer);
      input.forEach((value, i) => view.setFloat64(address + i * 8, value, true));
      const status = invoke(precision, k);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const code = text(invoke('status_name', status));
        throw new HelmholtzError(status, code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const pointer = invoke('result_ptr');
      const length = invoke('result_len');
      const result = new DataView(memory.buffer);
      return Object.freeze(Array.from({ length }, (_, i) => result.getFloat64(pointer + i * 8, true)));
    };
    /** Measured call: the deviation of `t`, then the plain list; gives value, deviation, flag, gradient.
     * @param {string} name @param {number} stdDev @param {ArrayLike<number>} args
     * @returns {ReadonlyArray<number>}
     */
    const callMeasured = (name, stdDev, args) => {
      const k = functionNames.indexOf(name);
      const input = [stdDev, ...Array.from(args)];
      const address = invoke('args', input.length);
      if (!address) return badCall('argument allocation rejected');
      const view = new DataView(memory.buffer);
      input.forEach((value, i) => view.setFloat64(address + i * 8, value, true));
      const status = invoke(precision === 'call' ? 'call_u' : 'call_u_f32', k);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const code = UNCERTAIN_STATUS[status] ?? text(invoke('status_name', status));
        throw new HelmholtzError(status, code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const pointer = invoke('result_ptr');
      const result = new DataView(memory.buffer);
      return Array.from({ length: invoke('result_len') }, (_, i) => result.getFloat64(pointer + i * 8, true));
    };
    /** @type {{[name: string]: Function}} */
    const api = { call };
    for (const [member, name, arguments_, schema] of members) {
      /** @param {...Argument} args */
      api[member] = (...args) => {
        const names = arguments_.split(' ');
        if (args.length !== names.length) return badCall(`${member} expects ${names.length} arguments`);
        const flat = args.flatMap((arg, i) => {
          const argName = names[i] ?? '';
          // one Slots entry for each component or pair
          if (argName === 'components' || argName === 'departurePairs') {
            const records = /** @type {ReadonlyArray<ArrayLike<number>>} */ (arg);
            return [records.length, ...Array.from(records).flatMap(record => Array.from(record))];
          }
          const values = typeof arg === 'number' ? [arg] : Array.from(/** @type {ArrayLike<number>} */ (arg));
          const counted = (name === 'sinh_cosh_terms' && names[i] === 'sinh') ||
            (name === 'saturation_p_from_ancillary' && ['pressure', 'liquid'].includes(names[i] ?? '')) ||
            (name === 'saturation_t_from_ancillary' && names[i] === 'liquid');
          const width = widths[argName];
          if (width !== undefined) return [values.length / width, ...values];
          return counted ? [values.length / 2, ...values] : values;
        });
        const values = call(name, flat);
        let at = 0;
        /** @param {Schema} fields @returns {Result} */
        const record = (fields) => Object.freeze(Object.fromEntries(fields.map(field =>
          typeof field === 'string' ? [field, values[at++]] : [field[0], record(field[1])])));
        const n = Array.isArray(args[0]) || ArrayBuffer.isView(args[0]) ? args[0].length : 0;
        const take = () => Object.freeze(values.slice(at, at += n));
        if (name === 'reducing_gerg' || name === 'reducing_lj')
          return Object.freeze({ ...record(['t_r', 'rho_r']), dt_dx: take(), drho_dx: take() });
        if (name === 'departure') return Object.freeze({ ...record(derivs), dx: take() });
        if (name === 'mixture_alpha' || name === 'mixture_alpha_departure') {
          return Object.freeze({ ...record([['ideal', derivs], ['residual', derivs]]),
            ideal_dx: take(), residual_dx: take() });
        }
        if (name === 'flash_trho') {
          const tag = values[at++];
          return tag === 0 ? Object.freeze({ tag, state: record(state) }) :
            Object.freeze({ tag, quality: values[at++], flash: record(quality) });
        }
        return schema === null ? values[0] : record(schema);
      };
      if (measured.has(name)) {
        const plain = api[member];
        const names = arguments_.split(' ');
        const tAt = names.indexOf('t');
        /** Plain numbers take the plain path at once; records are looked at only after a nonnumeric argument.
         * @param {...any} args
         */
        api[member] = (...args) => {
          let simple = true;
          for (let i = 0; i < args.length; i++) if (names[i] !== 'terms' && typeof args[i] !== 'number') simple = false;
          if (simple) return plain(...args);
          if (args.length !== names.length) return badCall(`${member} expects ${names.length} arguments`);
          let stdDev = 0;
          const numbers = args.map((arg, i) => {
            if (names[i] === 'terms' || typeof arg === 'number') return arg;
            const label = names[i] ?? '';
            if (isUncertainObject(arg)) {
              throw new HelmholtzError(STATUS.BAD_CALL, 'correlation_lost', label,
                'a RiceMath Uncertain object would lose its correlations; pass { value, stdDev } records');
            }
            if (!isRecord(arg)) return arg; // let the plain path name the error
            const { value, stdDev: u } = arg;
            if (typeof value !== 'number' || typeof u !== 'number' || !(u >= 0 && u <= Number.MAX_VALUE)) {
              throw new HelmholtzError(7, 'bad_std_dev', 'std_dev', `stdDev of input ${label} is negative, infinite or NaN`);
            }
            if (i === tAt) stdDev = u;
            else if (u > 0) {
              throw new HelmholtzError(STATUS.BAD_CALL, 'bad_call', label, `input ${label} takes no deviation here; only t does`);
            }
            return value;
          });
          if (numbers.some((v, i) => names[i] !== 'terms' && typeof v !== 'number')) return plain(...numbers);
          const flat = numbers.flatMap((v, i) => names[i] === 'terms' ? Array.from(v) : [v]);
          const [value, sd, flag, g] = callMeasured(name, stdDev, flat);
          const warnings = flag ? [{ kind: 'near_limit', input: 't' }] : [];
          for (const w of warnings) console.warn(`near_limit: ${w.input}`);
          return Object.freeze({ value, stdDev: sd, gradient: Object.freeze([g]),
            warnings: Object.freeze(warnings), unavailable: Object.freeze({}) });
        };
      }
    }
    return api;
  };
  const version = text(invoke('version'));
  const f64 = functions('call'), f32 = functions('call_f32');
  installNumberForms(f64, f32);
  installNumberForms(f32, f32);
  return Object.freeze({ version, exports, functionNames, f64: Object.freeze(f64), f32: Object.freeze(f32) });
}

/** Check the signed 64-bit input range. @param {unknown} value @returns {bigint} */
function integer64(value) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n))
    return badCall('expected a signed 64-bit bigint');
  return value;
}

/** Round a rational once, to nearest binary64 with ties to even.
 * @param {bigint} numerator @param {bigint} denominator @returns {number}
 */
function nearestRatio(numerator, denominator) {
  const negative = (numerator < 0n) !== (denominator < 0n);
  const n = numerator < 0n ? -numerator : numerator;
  const d = denominator < 0n ? -denominator : denominator;
  if (n === 0n) return 0;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  const top = shift >= 0 ? n << BigInt(shift) : n;
  const bottom = shift >= 0 ? d : d << BigInt(-shift);
  let q = top / bottom;
  const twice = (top % bottom) * 2n;
  if (twice > bottom || (twice === bottom && q % 2n !== 0n)) q++;
  const value = Number(q) * 2 ** (exponent - 52);
  return negative ? -value : value;
}

/** Convert exact inputs, refusing integers whose value binary64 cannot carry.
 * @param {unknown} input @param {boolean} whole @returns {number}
 */
function exactInput(input, whole) {
  if (typeof input === 'bigint') {
    const value = Number(integer64(input));
    if (BigInt(value) !== input) return badCall('integer is not exactly representable as a number');
    return value;
  }
  if (whole || typeof input !== 'object' || input === null || !('num' in input) || !('den' in input))
    return badCall('expected bigint or { num, den } with bigint parts');
  const num = integer64(input.num), den = integer64(input.den);
  if (den === 0n) return badCall('ratio denominator must not be zero');
  if (num % den === 0n) {
    const integer = num / den, value = Number(integer);
    if (BigInt(value) !== integer) return badCall('integer is not exactly representable as a number');
    return value;
  }
  return nearestRatio(num, den);
}

/** Round scalar and slot inputs before calling the single-precision module.
 * @param {any} value @returns {any}
 */
function singleInput(value) {
  if (typeof value === 'number') {
    const rounded = Math.fround(value);
    if (Number.isFinite(value) && !Number.isFinite(rounded)) return badCall('input exceeds the f32 range');
    return rounded;
  }
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<any>} */ (value), singleInput);
  return badCall('F32 inputs must be numbers or number slots');
}

/** Install generated form names using the existing slot ABI.
 * @param {{[name: string]: Function}} api @param {{[name: string]: Function}} single
 */
function installNumberForms(api, single) {
  for (const [member, positions, endings] of numberForms) {
    for (const ending of endings) {
      api[member + ending] = (...args) => {
        if (ending === 'F32') return single[member](...args.map(singleInput));
        return api[member](...args.map((arg, i) => positions.includes(i) ? exactInput(arg, ending === 'I64') : arg));
      };
    }
  }
}

// BEGIN GENERATED NUMBER FORMS
/** @type {ReadonlyArray<readonly [string, number[], string[]]>} */
const numberForms = [
  ['alpha0', [1, 2], ['F32', 'Ratio', 'I64']],
  ['alphar', [1, 2], ['F32', 'Ratio', 'I64']],
  ['powerTerms', [0, 1], ['F32', 'Ratio', 'I64']],
  ['gaussTerms', [0, 1], ['F32', 'Ratio', 'I64']],
  ['nonanalyticTerms', [0, 1], ['F32', 'Ratio', 'I64']],
  ['ancillaryPressure', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['ancillaryLiquidDensity', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['ancillaryVaporDensity', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['state', [1, 2], ['F32', 'Ratio', 'I64']],
  ['densityPt', [1, 2], ['F32', 'Ratio', 'I64']],
  ['flashPt', [1, 2], ['F32', 'Ratio', 'I64']],
  ['saturationT', [1, 2, 3], ['F32', 'Ratio', 'I64']],
  ['saturationP', [1, 2, 3, 4], ['F32', 'Ratio', 'I64']],
  ['virialB', [1], ['F32', 'Ratio', 'I64']],
  ['virialC', [1], ['F32', 'Ratio', 'I64']],
  ['boyleTemperature', [1, 2], ['F32', 'Ratio', 'I64']],
  ['surfaceTension', [0, 1], ['F32', 'Ratio', 'I64']],
  ['surfaceTensionDt', [0, 1], ['F32', 'Ratio', 'I64']],
  ['ancillaryPressureDt', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['ancillaryLiquidDensityDt', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['ancillaryVaporDensityDt', [0, 1, 2], ['F32', 'Ratio', 'I64']],
  ['sinhCoshTerms', [0], ['F32', 'Ratio', 'I64']],
  ['doubleExpTerms', [0, 1], ['F32', 'Ratio', 'I64']],
  ['spinodalDensities', [1], ['F32', 'Ratio', 'I64']],
  ['ancillaryTemperature', [0, 1, 2, 3], ['F32', 'Ratio', 'I64']],
  ['saturationPFromAncillary', [1, 2], ['F32', 'Ratio', 'I64']],
  ['stateDerived', [1, 2], ['F32', 'Ratio', 'I64']],
  ['vaporization', [1, 2, 3], ['F32', 'Ratio', 'I64']],
  ['saturationSlopes', [1, 2, 3], ['F32', 'Ratio', 'I64']],
  ['flashPh', [1, 2, 3, 4], ['F32', 'Ratio', 'I64']],
  ['flashPs', [1, 2, 3, 4], ['F32', 'Ratio', 'I64']],
  ['flashTq', [1, 2, 3, 4], ['F32', 'Ratio', 'I64']],
  ['flashPq', [1, 2, 3, 4, 5], ['F32', 'Ratio', 'I64']],
  ['flashTrho', [1, 2, 3, 4], ['F32', 'Ratio', 'I64']],
  ['virialBDt', [1], ['F32', 'Ratio', 'I64']],
  ['jouleThomsonZeroDensity', [1], ['F32', 'Ratio', 'I64']],
  ['jouleThomsonInversionZeroDensity', [1, 2], ['F32', 'Ratio', 'I64']],
  ['criticalPoint', [1, 2], ['F32', 'Ratio', 'I64']],
  ['saturationTFromAncillary', [1], ['F32', 'Ratio', 'I64']],
  ['saturationTFromSpinodal', [1], ['F32', 'Ratio', 'I64']],
  ['reducingGerg', [], ['F32']],
  ['reducingLj', [], ['F32']],
  ['mixtureAlpha', [2, 3, 4, 5], ['F32']],
  ['departure', [2, 3], ['F32']],
  ['mixtureAlphaDeparture', [2, 3, 5, 6], ['F32']],
  ['waterViscosity', [0, 1], ['F32', 'Ratio', 'I64']],
  ['waterViscosityEnhanced', [0, 1, 2, 3], ['F32', 'Ratio', 'I64']],
  ['waterConductivity', [0, 1], ['F32', 'Ratio', 'I64']],
  ['waterConductivityEnhanced', [0, 1, 2, 3, 4, 5, 6], ['F32', 'Ratio', 'I64']],
  ['meltingPressure', [1], ['F32', 'Ratio', 'I64']],
  ['meltingRange', [], ['F32']],
  ['sublimationPressure', [0], ['F32', 'Ratio', 'I64']],
];
// END GENERATED NUMBER FORMS
