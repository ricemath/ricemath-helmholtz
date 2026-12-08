# @ricemath/helmholtz

Pure-fluid thermodynamics from multiparameter Helmholtz equations of state, as a WebAssembly module
with a plain JavaScript wrapper. The package ships no real-fluid data: the caller supplies the
coefficients. The wrapper computes nothing; all results come from the WebAssembly module.

## Install

```sh
npm install @ricemath/helmholtz
```

Node 22 or later. `load()` with no argument reads the `helmholtz.wasm` file of the package;
`load(bytes)` takes module bytes or a compiled `WebAssembly.Module`.

## Example (Node)

```js
import { load, HelmholtzError } from '@ricemath/helmholtz';

const m = await load();
// Synthetic ideal-gas term coefficients, not a real-fluid model.
const ideal = [0, 0, 2.5, 0, 0];
console.log(m.version, m.f64.alpha0(ideal, 1, 1).a);
try {
  m.f64.powerTerms(-1, 1, []);
} catch (error) {
  if (error instanceof HelmholtzError) console.log(error.code, error.reason);
}
```

## Documentation

Functions, record layouts, units and errors: [docs/wasm.md](https://github.com/ricemath/ricemath-helmholtz-rust/blob/dev-001/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
