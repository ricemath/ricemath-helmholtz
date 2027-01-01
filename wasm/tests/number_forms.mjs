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

function camel(name) { return name.replace(/_([a-z])/g, (_, c) => c.toUpperCase()); }
const registry = (await readFile('docs/number-forms.tsv', 'utf8')).trimEnd().split('\n');
const columns = registry.shift().split('\t');
const rows = registry.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const declarations = await readFile('wasm/js/helmholtz.d.ts', 'utf8');
const page = await readFile('wasm/js/README.md', 'utf8');
const { examples } = await import('./generated_number_examples.mjs');
const examplesByMember = new Map(examples);
const plainDeclarations = declarations.split('// BEGIN GENERATED NUMBER FORMS')[0];
const maskFor = member => [...plainDeclarations.match(new RegExp(`  ${member}\\(([^\\n]+)\\):`))[1]
  .split(', ')].map((p, i) => p.endsWith(': number') && !/^(ice|phase):/.test(p) ? i : -1);

function outcome(call) {
  try { return { value: call() }; }
  catch (error) {
    if (!(error instanceof HelmholtzError)) throw error;
    return { status: error.status, input: error.input, reason: error.reason };
  }
}
function exactDecimal(value) {
  const [digits, exponent = '0'] = value.toString().toLowerCase().split('e');
  const decimals = (digits.split('.')[1] ?? '').length - Number(exponent);
  const num = BigInt(digits.replace('.', ''));
  return decimals >= 0 ? { num, den: 10n ** BigInt(decimals) } : { num: num * 10n ** BigInt(-decimals), den: 1n };
}
function single(value) {
  return typeof value === 'number' ? Math.fround(value) : Array.from(value, single);
}

test('registry coverage: each enabled form exists or has a concrete page exception', () => {
  for (const row of rows) {
    const member = camel(row.function);
    if (!(member in m.f64)) {
      assert.ok(page.includes(`\`${row.function}\``), `no page reason for ${row.function}`);
      continue;
    }
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      for (const api of [m.f64, m.f32]) {
        assert.equal(typeof api[member + suffix], row[column] === '-' ? 'undefined' : 'function', member + suffix);
      }
      if (row[column] !== '-' && row.example) assert.ok(examplesByMember.has(member), `no registry example for ${member}`);
    }
  }
});

for (const row of rows) {
  const member = camel(row.function);
  if (!(member in m.f64)) continue;
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
    if (row[column] === '-') continue;
    test(`${member}${suffix}: registry example matches the plain API`, () => {
      const args = examplesByMember.get(member) ?? [0]; // meltingRange has only an enum argument.
      const mask = maskFor(member);
      for (const api of [m.f64, m.f32]) {
        const input = suffix === 'F32' ? args : args.map((x, i) => !mask.includes(i) ? x :
          suffix === 'Ratio' ? exactDecimal(x) : BigInt(Math.trunc(x)));
        const reference = suffix === 'I64' ? args.map((x, i) => mask.includes(i) ? Math.trunc(x) : x) : args;
        assert.deepEqual(outcome(() => api[member + suffix](...input)),
          outcome(() => suffix === 'F32' ? m.f32[member](...reference.map(single)) : api[member](...reference)));
      }
    });
  }
}

test('ratio rounding handles signed limits, cancellation, and ties to even', () => {
  const terms = [-1, 1];
  // Empty ancillary terms give the critical density unchanged, exposing the conversion.
  const calculate = ratio => m.f64.ancillaryLiquidDensityRatio(2n, ratio, 1n, []);
  for (const [input, expected] of [
    [{ num: (1n << 63n) - 1n, den: (1n << 63n) - 1n }, 1],
    [{ num: 9007199254740993n, den: 9007199254740992n }, 1],
    [{ num: 9007199254740995n, den: 9007199254740992n }, 1 + 2 ** -51],
    [{ num: -3n, den: -2n }, 1.5],
    [1n << 62n, 2 ** 62],
    [{ num: -(1n << 63n), den: -1n }, 2 ** 63],
  ]) assert.equal(calculate(input), expected);
  assert.throws(() => m.f64.surfaceTensionI64(1.5, 1n, terms), HelmholtzError);
});
