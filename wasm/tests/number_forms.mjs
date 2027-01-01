// Given the number-form registry, every supported binding has its listed forms and numeric guards.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, HelmholtzError } from '../js/helmholtz.js';
const m = await load(await readFile('target/wasm/helmholtz.wasm'));

test('rounded ratio inputs reject unsafe integers and invalid denominators', () => {
  for (const api of [m.f64, m.f32]) {
    assert.equal(typeof api.waterViscosityRatio, 'function');
    for (const value of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n,
      { num: 1n, den: 0n }, { num: 9007199254740993n, den: 1n }]) {
      assert.throws(() => api.waterViscosityRatio(value, 1n), HelmholtzError);
    }
    assert.equal(api.waterViscosityRatio(300n, { num: 1n, den: 1n }), api.waterViscosity(300, 1));
    assert.equal(api.waterViscosityI64(300n, 1n), api.waterViscosity(300, 1));
    assert.throws(() => api.waterViscosityF32(1e40, 1), HelmholtzError);
    assert.equal(api.waterViscosityF32(300.1, 1.1), m.f32.waterViscosity(Math.fround(300.1), Math.fround(1.1)));
  }
});
