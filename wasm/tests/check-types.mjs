// Given declarations and a module, then runtime values and Functions agree exactly.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/helmholtz.js';
const source = await readFile(new URL('../js/helmholtz.js', import.meta.url), 'utf8');
const declarations = await readFile(new URL('../js/helmholtz.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const values = names(source, /^export (?:async )?(?:const|class|function) (\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(values, names(declarations, /^export declare (?:const|class|function) (\w+)/gm));
const functions = declarations.match(/export interface Functions \{([\s\S]*?)^\}/m);
assert.ok(functions, 'Functions declaration missing');
const module = await wrapper.load(await readFile(process.argv[2] ?? 'target/wasm/helmholtz.wasm'));
const bodies = [...declarations.matchAll(/export interface Functions \{([\s\S]*?)^\}/gm)].map(m => m[1]).join('\n');
const members = [...new Set(names(bodies, /^  (\w+)\(/gm))].sort();
assert.deepEqual(members, Object.keys(module.f64).sort());
assert.deepEqual(members, Object.keys(module.f32).sort());
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal('private' in pkg, false, 'the npm package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies'])
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
console.log(`types check: ${values.length} value exports, ${members.length} Functions members`);
