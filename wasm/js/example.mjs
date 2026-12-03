import { readFile } from 'node:fs/promises';
import { load, HelmholtzError } from './helmholtz.js';

const m = await load(await readFile(process.argv[2]));
// Synthetic ideal gas and term coefficients, not a real-fluid model.
const ideal = [0, 0, 2.5, 0, 0];
const fluid = [300, 1000, 8.314, 0.028, 300, 1e6, 1000, 5000,
  ...ideal, 0, 0, 0];
console.log(`alpha0 a=${m.f64.alpha0(ideal, 1, 1).a}`);
console.log(`powerTerms a=${m.f64.powerTerms(0.5, 1, [1, 1, 0, 0, 0]).a}`);
console.log(`ancillaryPressure p=${m.f64.ancillaryPressure(300, 1e6, 300, []).toPrecision(12)}`);
const point = m.f64.state(fluid, 300, 1);
console.log(`state p=${point.p.toPrecision(12)} cp=${point.cp.toPrecision(12)}`);
console.log(`virialB B=${m.f32.virialB(fluid, 300)}`);
try {
  m.f64.powerTerms(-1, 1, []);
} catch (error) {
  if (!(error instanceof HelmholtzError)) throw error;
  console.log(`error status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
