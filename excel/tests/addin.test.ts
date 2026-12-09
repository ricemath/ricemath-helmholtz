import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  unlinkSync,
  cpSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(t: { after: (fn: () => void) => void }): string {
  const dir = mkdtempSync(join(tmpdir(), "helmholtz-addin-"));
  t.after((): void => {
    rmSync(dir, { recursive: true, force: true });
  });
  for (const path of ["excel", "wasm/js"]) {
    cpSync(new URL(path, root), join(dir, path), { recursive: true });
  }
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given generated metadata, when checked, then all 37 functions match", (t): void => {
  const dir = sandbox(t);
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const json = readFileSync(join(dir, "excel/generated/functions.json"), "utf8");
  const metadata = JSON.parse(json) as { functions: { id: string }[] };
  assert.equal(metadata.functions.length, 37);
  assert.ok(json.endsWith("\n"));
});
await test("Given changed JSDoc, when checked, then the function is named", (t): void => {
  const dir = sandbox(t);
  const path = join(dir, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  const generated = join(dir, "excel/generated/functions.json");
  const before = readFileSync(generated, "utf8");
  for (const replacement of ["@param terms Changed text.", "@param terms"]) {
    writeFileSync(path, original.replace(/@param terms[^\n]*/, replacement));
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /ANCILLARY_PRESSURE/);
    assert.equal(readFileSync(generated, "utf8"), before);
  }
  writeFileSync(path, original.replace("Vapor pressure from a caller-supplied ancillary fit.", ""));
  assert.match(String(run(dir, "functions-json").stderr), /ANCILLARY_PRESSURE/);
});
await test("Given a manifest, when checked, then invalid input fails", (t): void => {
  const dir = sandbox(t);
  const path = join(dir, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const changed of [
    original.replace("HELMHOLTZ", "OTHER"),
    original.replaceAll("excel/src/functions.html", "missing.html"),
    original.replace("</OfficeApp>", "</Broken>"),
    original.replace("0.1.1.0", "0.2.0.0"),
    original.replace("de029350-f563-42b7-9cf6-37bfc1a27170", "invalid-guid"),
    original.replace('Functions.Metadata"/>', 'Missing.Metadata"/>'),
    original.replaceAll("https://localhost:3000/", "https://example.invalid/"),
  ]) {
    writeFileSync(path, changed);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given Office ready, when loaded, then all ids are associated", async (): Promise<void> => {
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const members = await import("../src/functions.ts");
  let ready: (() => Promise<void>) | undefined;
  const ids: string[] = [];
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
    CustomFunctions: {
      associate: (id: string, fn: unknown): void => {
        assert.equal(fn, Reflect.get(members, id.toLowerCase()));
        ids.push(id);
      },
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
    },
  });
  const { associations } = await import("../src/register.ts");
  assert.deepEqual(
    Object.keys(associations).sort(),
    metadata.functions.map((fn): string => fn.id).sort(),
  );
  assert.ok(ready);
  // Initialization uses a real module when supplied by the gate.
  const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
  if (!wasmPath) return;
  const fetchOriginal = globalThis.fetch;
  globalThis.fetch = (): Promise<Response> =>
    Promise.resolve(new Response(Uint8Array.from(readFileSync(wasmPath))));
  try {
    await ready();
    assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
    assert.throws(() => associations.ANCILLARY_PRESSURE([], NaN, NaN, NaN), { message: "#NUM!" });
    assert.throws(() => associations.VIRIAL_B([[]], NaN), { message: "#VALUE!" });
  } finally {
    globalThis.fetch = fetchOriginal;
  }
});

await test("Given inputs, when built, then resources retain their paths", (t): void => {
  const dir = sandbox(t);
  const out = join(dir, "dist");
  const result = run(dir, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const path of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/helmholtz.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ]) {
    assert.ok(existsSync(join(out, path)), path);
  }
  assert.match(String(result.stdout), /SKIPPED: helmholtz.wasm is not built/);
  unlinkSync(join(dir, "excel/src/functions.html"));
  assert.notEqual(run(dir, "build", out).status, 0);
});
