// Given the wasm module, when measured records reach the in-scope JavaScript functions, then the results agree
// with tests/data/uncertain_reference.tsv and the plain calls do not change.
// Usage: node --test wasm/tests/uncertain.mjs (module path: HELMHOLTZ_WASM, default target/wasm/helmholtz.wasm).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { HelmholtzError, load } from '../js/helmholtz.js';

const wasmPath = process.env.HELMHOLTZ_WASM ?? new URL('../../target/wasm/helmholtz.wasm', import.meta.url);
const m = await load(await readFile(wasmPath));
// Same synthetic terms as tests/uncertain.rs: not a real-fluid model.
const TERMS = [-4.0, 1.5, 1.25, 2.5, 0.75, 1.75];
const TC = 250.0;
const XC = 2.0e6;
const members = {
  ancillary_pressure: ['ancillaryPressure', true], ancillary_pressure_dt: ['ancillaryPressureDt', true],
  ancillary_liquid_density: ['ancillaryLiquidDensity', true], ancillary_liquid_density_dt: ['ancillaryLiquidDensityDt', true],
  ancillary_vapor_density: ['ancillaryVaporDensity', true], ancillary_vapor_density_dt: ['ancillaryVaporDensityDt', true],
  surface_tension: ['surfaceTension', false], surface_tension_dt: ['surfaceTensionDt', false],
};
const call = (api, name, t) => {
  const [member, crit] = members[name];
  return crit ? api[member](TC, XC, t, TERMS) : api[member](TC, t, TERMS);
};
const bits = (x) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };

test('JavaScript reference results: value bits, stdDev and gradient', async () => {
  const text = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
  let rows = 0;
  for (const line of text.split('\n').filter(l => l.startsWith('anc\t'))) {
    const f = line.split('\t');
    const [t, u, g, want] = [f[2], f[3], f[4], f[5]].map(Number);
    const r = call(m.f64, f[1], { value: t, stdDev: u });
    assert.ok(Math.abs(r.stdDev - want) <= 1e-9 * Math.abs(want), line);
    assert.ok(Math.abs(r.gradient[0] - g) <= 1e-9 * Math.abs(g), line);
    assert.equal(bits(r.value), bits(call(m.f64, f[1], t)), line);
    rows++;
  }
  assert.equal(rows, 48);
  for (const name of Object.keys(members)) {
    const exact = call(m.f64, name, { value: 200, stdDev: 0 });
    assert.equal(exact.stdDev, 0);
    assert.equal(bits(exact.value), bits(call(m.f64, name, 200)));
    assert.equal(typeof call(m.f64, name, 200), 'number');
  }
});

test('JavaScript invalid inputs name the field or the loss of correlation', () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => call(m.f64, 'ancillary_pressure', { value: 200, stdDev: bad }),
      (e) => e instanceof HelmholtzError && e.code === 'bad_std_dev' && e.input === 'std_dev');
  }
  assert.throws(() => call(m.f64, 'surface_tension', { value: 200, stdDev: 1, correlations: [[1]] }),
    (e) => e instanceof HelmholtzError && e.code === 'correlation_lost');
  assert.throws(() => call(m.f64, 'surface_tension', { value: 300, stdDev: 1 }),
    (e) => e instanceof HelmholtzError && e.input === 't');
});

test('JavaScript input limits: near_limit in warnings and console.warn', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (text) => seen.push(text);
  try {
    const r = call(m.f64, 'ancillary_pressure', { value: 249.9, stdDev: 0.2 });
    assert.deepEqual(r.warnings, [{ kind: 'near_limit', input: 't' }]);
    assert.deepEqual(seen, ['near_limit: t']);
    assert.ok(Number.isFinite(r.value) && Number.isFinite(r.stdDev));
    seen.length = 0;
    assert.deepEqual(call(m.f64, 'ancillary_pressure', { value: 200, stdDev: 0.2 }).warnings, []);
    assert.deepEqual(seen, []);
  } finally {
    console.warn = original;
  }
});

test('JavaScript jump outputs: an infinite slope with a deviation raises an error', () => {
  assert.throws(() => m.f64.surfaceTensionDt(TC, { value: TC, stdDev: 0.1 }, [1.0, 1.5]),
    (e) => e instanceof HelmholtzError && e.code === 'unavailable' && e.status === 9);
  assert.ok(m.f64.surfaceTension(TC, { value: 249, stdDev: 0.1 }, [1.0, 0.5]).value > 0);
});

test('JavaScript plain compatibility: plain numbers and f32 keep their results', () => {
  assert.equal(typeof m.f32.ancillaryPressure(TC, XC, 200, TERMS), 'number');
  const r = m.f32.ancillaryPressure(TC, XC, { value: 200, stdDev: 0.5 }, TERMS);
  assert.equal(bits(r.value), bits(m.f32.ancillaryPressure(TC, XC, 200, TERMS)));
  assert.throws(() => m.f64.ancillaryPressure(TC, XC, 'x', TERMS));
});

test('JavaScript documentation and declarations list the plain overload first', async () => {
  const dts = await readFile(new URL('../js/helmholtz.d.ts', import.meta.url), 'utf8');
  for (const [member] of Object.values(members)) {
    const lines = dts.split('\n').filter(l => l.startsWith(`  ${member}(`));
    assert.equal(lines.length, 2, member);
    assert.match(lines[0], /: number;$/);
    assert.match(lines[1], /t: number \| Measured.*: UncertainResult;$/);
  }
  for (const page of ['../../wasm/js/README.md', '../../docs/wasm.md']) {
    const text = await readFile(new URL(page, import.meta.url), 'utf8');
    const at = text.indexOf('## Measured inputs');
    assert.ok(at > 0, page);
    assert.doesNotMatch(text.slice(0, at), /uncertain|stdDev/i, page);
    assert.match(text.slice(at), /independent/);
    assert.match(text.slice(at), /gradient/);
    assert.match(text.slice(at), /plain calls do not change/i);
  }
});
