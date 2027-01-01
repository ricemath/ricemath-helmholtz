// Given the wasm module, when the water, melting and sublimation functions get a measured t, then they
// agree with tests/data/uncertain_reference.tsv and the C header is covered by the JavaScript members.
// Usage: node --test wasm/tests/water_uncertain.mjs (module path: HELMHOLTZ_WASM, default target/wasm/helmholtz.wasm).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { HelmholtzError, load } from '../js/helmholtz.js';

const wasmPath = process.env.HELMHOLTZ_WASM ?? new URL('../../target/wasm/helmholtz.wasm', import.meta.url);
const m = await load(await readFile(wasmPath));
const bits = (x) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };
const ICE = { Ih: 0, III: 1, V: 2, VI: 3, VII: 4 };

test('melting and sublimation pressure: reference gradient and standard deviation, value bits of the plain call', async () => {
  const text = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
  let rows = 0;
  for (const line of text.split('\n').filter(l => l.startsWith('wat\t'))) {
    const f = line.split('\t');
    const [t, u, g, want] = [f[2], f[3], f[4], f[5]].map(Number);
    const melting = f[1].startsWith('melting_pressure_');
    const ice = melting ? ICE[f[1].slice('melting_pressure_'.length)] : 0;
    const r = melting ? m.f64.meltingPressure(ice, { value: t, stdDev: u }) : m.f64.sublimationPressure({ value: t, stdDev: u });
    const plain = melting ? m.f64.meltingPressure(ice, t) : m.f64.sublimationPressure(t);
    assert.ok(Math.abs(r.stdDev - want) <= 1e-9 * Math.abs(want), line);
    assert.ok(Math.abs(r.gradient[0] - g) <= 1e-9 * Math.abs(g), line);
    assert.equal(bits(r.value), bits(plain), line);
    rows++;
  }
  assert.equal(rows, 36);
});

test('viscosity and conductivity: value bits, gradient against a central difference, exact t gives 0', () => {
  const cases = [
    ['waterViscosity', (t) => [t, 998], 298.15],
    ['waterViscosityEnhanced', (t) => [t, 322, 0.001, 0.00001], 647.35],
    ['waterConductivity', (t) => [t, 998], 298.15],
    ['waterConductivityEnhanced', (t) => [t, 998, 4200, 4000, 0.001, 0, 0], 298.15],
  ];
  for (const [member, args, t0] of cases) {
    const r = m.f64[member](...(([t, ...rest]) => [{ value: t, stdDev: 0.5 }, ...rest])(args(t0)));
    assert.equal(bits(r.value), bits(m.f64[member](...args(t0))), member);
    assert.ok(r.stdDev > 0 && Number.isFinite(r.stdDev), member);
    const h = 1e-4;
    const fd = (m.f64[member](...args(t0 + h)) - m.f64[member](...args(t0 - h))) / (2 * h);
    assert.ok(Math.abs(r.gradient[0] - fd) <= 1e-5 * Math.abs(fd) + 1e-12, `${member}: ${r.gradient[0]} against ${fd}`);
    assert.ok(Math.abs(r.stdDev - 0.5 * Math.abs(r.gradient[0])) <= 1e-12 * r.stdDev, member);
    const exact = m.f64[member](...(([t, ...rest]) => [{ value: t, stdDev: 0 }, ...rest])(args(t0)));
    assert.equal(exact.stdDev, 0, member);
    assert.equal(typeof m.f32[member](...args(t0)), 'number', member);
  }
});

test('invalid inputs: the error names the input', () => {
  assert.throws(() => m.f64.waterViscosity({ value: 298.15, stdDev: 0.5 }, -1),
    (e) => e instanceof HelmholtzError && e.input === 'rho');
  assert.throws(() => m.f64.waterConductivity({ value: 0, stdDev: 0.5 }, 998),
    (e) => e instanceof HelmholtzError && e.input === 't');
  assert.throws(() => m.f64.sublimationPressure({ value: 300, stdDev: 0.5 }),
    (e) => e instanceof HelmholtzError && e.input === 't');
  assert.throws(() => m.f64.meltingPressure(0, { value: 260, stdDev: -1 }),
    (e) => e instanceof HelmholtzError && e.code === 'bad_std_dev');
  assert.throws(() => m.f64.waterViscosity({ value: 298.15, stdDev: 0.5 }, { value: 998, stdDev: 1 }),
    (e) => e instanceof HelmholtzError);
});

// Each function of the C header (without the `_f32` forms) has a member of the same name in camel case.
// Exceptions: the two error functions and the version are the fields `HelmholtzError.code` and `version`.
test('coverage: every function of the C header is a member of the JavaScript API', async () => {
  const header = await readFile(new URL('../../capi/include/ricemath_helmholtz.h', import.meta.url), 'utf8');
  const exceptions = new Set(['error_kind', 'error_kind_name', 'version']);
  const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
  const names = [...header.matchAll(/^[A-Za-z_0-9 *]+?\brm_helmholtz_([a-z0-9_]+)\(/gm)]
    .map(x => x[1]).filter(n => !n.endsWith('_f32') && !exceptions.has(n))
    // The forms of this language come with its own task.
    .filter(n => !/_(ratio|i64)$/.test(n) || !header.includes(`rm_helmholtz_${n.replace(/_(ratio|i64)$/, '')}(`));
  assert.ok(names.length > 40);
  const missing = names.filter(n => typeof m.f64[camel(n)] !== 'function');
  assert.deepEqual(missing, [], `missing from the JavaScript API: ${missing.join(', ')}`);
});
