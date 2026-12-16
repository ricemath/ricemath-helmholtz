// Given the native stream, then every numbered call has identical status, bits and field.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, HelmholtzError } from '../js/helmholtz.js';
const compiled = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/helmholtz.wasm'));
assert.deepEqual(WebAssembly.Module.imports(compiled), []);
const m = await load(compiled);
const buffer = new DataView(new ArrayBuffer(8));
const decode = text => text === '-' ? [] : text.split(',').map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  buffer.setBigUint64(0, BigInt(`0x${hex}`), true); return buffer.getFloat64(0, true);
});
const encode = values => values.length ? values.map(value => {
  buffer.setFloat64(0, value, true); return buffer.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(',') : '-';
let count = 0, differences = 0, end;
const seen = new Set();
const examples = new Map();
const lines = (await readFile(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n');
for (const line of lines) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined); assert.match(line, /^END [0-9]+$/); end = Number(line.slice(4)); continue;
  }
  assert.equal(end, undefined, 'row after END');
  const fields = line.split('\t'); assert.equal(fields.length, 8);
  const [tag, type, number, label, args, results, status, field] = fields;
  assert.equal(tag, 'R'); assert.ok(['53', '24'].includes(type));
  const k = Number(number); assert.ok(Number.isInteger(k) && k >= 0 && k < m.functionNames.length);
  const api = type === '53' ? m.f64 : m.f32;
  const input = decode(args); decode(results);
  let got = '-', code = 0, detail = '-';
  try { got = encode(api.call(m.functionNames[k], input)); }
  catch (error) {
    if (!(error instanceof HelmholtzError)) throw error;
    code = error.status; detail = error.input || '-';
  }
  if (got !== results || String(code) !== status || detail !== field) {
    if (differences++ < 20) console.error(`${label}: ${type}/${k}: ${got} ${code} ${detail}; expected ${results} ${status} ${field}`);
  }
  if (code === 0 && [2, 5, 16].includes(k)) examples.set(`${type}/${k}`, { api, k, input, results });
  seen.add(`${type}/${k}`); count++;
}
assert.equal(count, end, 'END count differs or is missing');
// The critical module (the last three) has no fixture rows; wasm/tests/critical.rs compares it with Rust.
for (const type of ['53', '24']) for (let k = 0; k < m.functionNames.indexOf('critical_point'); k++)
  assert.ok(seen.has(`${type}/${k}`), `no fixture line for ${type}/${k}`);
assert.equal(examples.size, 6);
for (const { api, k, input: a, results } of examples.values()) {
  const value = k === 2 ? Object.values(api.powerTerms(a[0], a[1], a.slice(2))) :
    k === 5 ? [api.ancillaryPressure(a[0], a[1], a[2], a.slice(3))] :
      [api.surfaceTension(a[0], a[1], a.slice(2))];
  assert.equal(encode(value), results, 'named member differs from call');
}
assert.equal(differences, 0, `${differences} fixture differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
