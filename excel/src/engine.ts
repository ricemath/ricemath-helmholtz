import { HelmholtzError, STATUS } from "../../wasm/js/helmholtz.js";
import type { Loaded } from "../../wasm/js/helmholtz.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Loaded | undefined;
let errorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { name: code });

/** Set the caller-loaded wasm instance; only its f64 API is used. */
export function setEngine(value: Loaded): void {
  current = value;
}

/** Return the instance after initialization. */
export function engine(): Loaded {
  if (!current) throw new Error("Helmholtz engine is not initialized");
  return current;
}

/** Inject the Office.js error constructor through a factory. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Build the add-in error for a code and a reason; the reason is the text Excel can show. */
export function fail(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

/** Translate numerical failures while preserving unrelated exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof HelmholtzError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
