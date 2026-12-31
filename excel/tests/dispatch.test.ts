import assert from "node:assert/strict";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { HelmholtzError, load, STATUS } from "../../wasm/js/helmholtz.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  ancillary_pressure,
  ancillary_liquid_density,
  ancillary_vapor_density,
  surface_tension,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(path, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);

await test("four ancillary functions equal f64 members bit for bit", (): void => {
  const terms = [
    [-0.5, 1.25],
    [0.125, 2],
  ];
  for (const t of [200, 399.999999, 400]) {
    assert.equal(
      ancillary_pressure(terms, 400, 2e6, t),
      loaded.f64.ancillaryPressure(400, 2e6, t, terms.flat()),
    );
    assert.equal(
      ancillary_liquid_density(terms, 400, 800, t),
      loaded.f64.ancillaryLiquidDensity(400, 800, t, terms.flat()),
    );
    assert.equal(
      ancillary_vapor_density(terms, 400, 800, t),
      loaded.f64.ancillaryVaporDensity(400, 800, t, terms.flat()),
    );
    assert.equal(surface_tension(terms, 400, t), loaded.f64.surfaceTension(400, t, terms.flat()));
  }
  assert.equal(surface_tension([], 400, 200), loaded.f64.surfaceTension(400, 200, []));
});

await test("invalid input maps to NUM and names the input", (): void => {
  assert.throws(
    (): number => ancillary_pressure([], -1, 2e6, 200),
    (error: unknown): boolean =>
      error instanceof Error && error.name === "#NUM!" && error.message.includes("t_crit"),
  );
});

await test("error kinds map through the injected factory; unrelated exceptions pass", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  try {
    for (const status of [1, 257, 2, 3, 4, 5, 6, 100]) {
      const kind = status & 255;
      const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): never =>
          call((): never => {
            throw new HelmholtzError(status, "failure", "t", "test reason");
          }),
        new RegExp(`${code}:.*t.*test reason`),
      );
    }
    const original = new Error("unrelated");
    assert.throws(
      (): never =>
        call((): never => {
          throw original;
        }),
      (error: unknown): boolean => error === original,
    );
    assert.equal(
      call((): number => 42),
      42,
    );
  } finally {
    setErrorFactory((code: string, message: string): Error =>
      Object.assign(new Error(message), { name: code }),
    );
  }
});

await test("Excel gate requires absent tools and leaves Excel files unchanged", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const start = gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:');
  assert.ok(start > 0);
  const directory = new URL("../", import.meta.url);
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file: string): Promise<string> => readFile(new URL(file, directory), "utf8")),
  );
  const end = gate.indexOf('step "gate prerequisite regression tests"', start);
  assert.ok(end > start);
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.throws(
      (): string =>
        execFileSync(
          "bash",
          [
            "-c",
            `set -euo pipefail
command() { [ "$2" != "${tool}" ]; }
rustup() { printf '%s\\n' thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; }
perl() { :; }
python3() { :; }
cargo() { case "$*" in "fmt --version"|"clippy --version") return 0;; esac; return 73; }
${gate.slice(start, end)}`,
          ],
          {
            encoding: "utf8",
            stdio: "pipe",
            env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" },
          },
        ),
      (error: unknown): boolean =>
        error instanceof Error &&
        "status" in error &&
        error.status === 1 &&
        "stderr" in error &&
        String(error.stderr).includes(`required tool ${tool} is not installed`) &&
        "stdout" in error &&
        !/SKIPPED|GATE GREEN/.test(String(error.stdout)),
    );
  }
  const after = await Promise.all(
    files.map((file: string): Promise<string> => readFile(new URL(file, directory), "utf8")),
  );
  assert.deepEqual(after, before);
});

await test("Excel lint rejects exceptions without a rule or reason", async (): Promise<void> => {
  const lint = await readFile(new URL("../../tools/lint.sh", import.meta.url), "utf8");
  const start = lint.indexOf("bad_excel=$(");
  const end = lint.indexOf("eslint --config excel/eslint.config.mjs", start);
  assert.ok(start > 0 && end > start);
  const directory = await mkdtemp(join(tmpdir(), "helmholtz-excel-"));
  const source = join(directory, "invalid.ts");
  const check = lint.slice(start, end).replace(" excel --include", ` '${directory}' --include`);
  const script = `check_excel() {
${check}
}
check_excel`;
  const directive = ["eslint", "disable"].join("-");
  for (const comment of [
    `// ${directive}`,
    `// ${directive}-next-line no-console`,
    `// ${directive}-next-line -- reason`,
  ]) {
    await writeFile(source, comment);
    assert.throws(
      (): Buffer => execFileSync("bash", ["-c", script], { stdio: "pipe" }),
      (error: unknown): boolean =>
        error instanceof Error &&
        "status" in error &&
        error.status === 1 &&
        "stdout" in error &&
        String(error.stdout).includes(`${source}:1:`),
    );
  }
  await writeFile(source, `// ${directive}-next-line no-console -- justified`);
  execFileSync("bash", ["-c", script]);
});
