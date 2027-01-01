// Given docs/c-api.md and the static C library (target/release/libricemath_helmholtz_capi.a),
// when each example block (a c block followed by a text block) is compiled and run, then its output equals
// the text block; each public function has its own section with the seven labels in order;
// every link is absolute https or a # link.
// Usage: node --test capi/tests/page_examples.mjs, after `cargo build --release -p ricemath-helmholtz-capi`.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const lib = process.env.RICEMATH_HELMHOLTZ_CAPI_LIB || join(root, 'target/release/libricemath_helmholtz_capi.a');
const page = await readFile(join(root, 'docs/c-api.md'), 'utf8');
const header = await readFile(join(root, 'capi/include/ricemath_helmholtz.h'), 'utf8');

function prelude() {
  const marker = 'Every example below follows this set-up code.';
  const at = page.indexOf(marker);
  assert.ok(at >= 0, 'set-up marker is missing');
  const match = /```c\n([\s\S]*?)\n```/.exec(page.slice(at));
  assert.ok(match, 'set-up block is missing');
  return match[1];
}

function examples() {
  const re = /```c\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n([\s\S]*?)\n```/g;
  return [...page.matchAll(re)].map(m => ({ code: m[1], expected: m[2] }));
}

function functionNames() {
  const names = [...header.matchAll(/^int32_t rm_helmholtz_(\w+)\(/gm)].map(m => m[1]);
  return names.filter(n => !n.endsWith('_f32') && n !== 'error_kind')
    .filter(n => !/_(ratio|i64)$/.test(n) || !names.includes(n.replace(/_(ratio|i64)$/, '')));
}

test('each public function has its own section with the seven labels in order', () => {
  const names = functionNames();
  assert.equal(names.length, 40);
  const labels = ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'];
  for (const name of names) {
    const start = page.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const end = page.indexOf('\n#', start + 5);
    const text = page.slice(start, end);
    assert.ok(text.includes(`rm_helmholtz_${name}(`), `${name}: the C declaration is missing`);
    let at = 0;
    for (const label of labels) {
      const found = text.indexOf(`- **${label}:**`, at);
      assert.ok(found >= 0, `${name}: label ${label} missing or out of order`);
      at = found;
    }
  }
});

test('every link is absolute https or a # link', () => {
  const targets = [...page.matchAll(/\]\(([^)]*)\)/g)].map(m => m[1]);
  for (const target of targets) {
    assert.ok(target.startsWith('https://') || target.startsWith('#'), `link is not https: ${target}`);
  }
});

test('every example compiles, runs and prints the text that follows it', async () => {
  const all = examples();
  assert.ok(all.length >= 39, `only ${all.length} examples`);
  const setup = prelude();
  const tmp = await mkdtemp(join(tmpdir(), 'helmholtz-c-page-'));
  try {
    for (const [index, { code, expected }] of all.entries()) {
      const source = code.includes('int main') ? code
        : `${setup}\n\nint main(void) {\n${code}\n    return 0;\n}\n`;
      const file = join(tmp, `example${index}.c`);
      const exe = join(tmp, `example${index}`);
      await writeFile(file, source);
      execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-Wno-unused-const-variable',
        '-I', join(root, 'capi/include'), file, lib, '-ldl', '-lpthread', '-lm', '-o', exe]);
      const actual = execFileSync(exe, { encoding: 'utf8' }).trimEnd();
      assert.equal(actual, expected, `example ${index} prints other text:\n${code}`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
