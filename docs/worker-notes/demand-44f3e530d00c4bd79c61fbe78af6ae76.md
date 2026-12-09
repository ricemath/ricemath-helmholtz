# HELM-REFACTORY-8 (second attempt)
The earlier attempt already committed the one-line JSDoc fix of the TS2322 in wasm/js/helmholtz.js.
Plan: check it against base by compiling the .js directly (the lint tsconfig prefers helmholtz.d.ts), then run tools/gate.sh to GATE GREEN.
baseline.txt has no helmholtz.js entry, so it needs no change.
