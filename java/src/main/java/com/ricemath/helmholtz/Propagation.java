package com.ricemath.helmholtz;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.List;

/** Calls of the C _propagate exports for the scoped functions. */
final class Propagation {
    private Propagation() { }
    /** Logger for near_limit results. */
    private static final System.Logger LOG = System.getLogger("com.ricemath.helmholtz");

    /** Split measured inputs into value and standard deviation arrays.
     * @param inputs measured inputs in plain-call order
     * @return value array, then standard deviation array
     */
    static double[][] split(Measured... inputs) {
        double[] value = new double[inputs.length];
        double[] stdDev = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            value[i] = inputs[i].value();
            stdDev[i] = inputs[i].stdDev();
        }
        return new double[][]{value, stdDev};
    }

    /** Run one measured call through the C propagate export.
     * @param fn C function name without the rm_helmholtz_ prefix
     * @param inputs names of the measured inputs, in order
     * @param lead layouts of the exact leading C arguments
     * @param leadValues values of the exact leading C arguments
     * @param measured measured inputs in plain-call order
     * @return the result with the full gradient and its warnings
     */
    static Uncertain measured(String fn, String[] inputs, MemoryLayout[] lead, Object[] leadValues,
                              Measured... measured) {
        double[][] parts = split(measured);
        return run(fn, inputs, lead, leadValues, parts[0], parts[1], null);
    }

    /** Run one propagate call on arrays.
     * @param fn C function name without the rm_helmholtz_ prefix
     * @param inputs names of the measured inputs, in order
     * @param lead layouts of the exact leading C arguments
     * @param leadValues values of the exact leading C arguments
     * @param value input values
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return the result with the full gradient and its warnings
     */
    static Uncertain run(String fn, String[] inputs, MemoryLayout[] lead, Object[] leadValues,
                         double[] value, double[] stdDev, double[][] correlation) {
        int n = inputs.length;
        if (value == null || stdDev == null || value.length != n || stdDev.length != n) {
            throw new IllegalArgumentException(fn + " needs " + n + " values and standard deviations");
        }
        double[] flat = null;
        if (correlation != null) {
            if (correlation.length != n) throw new IllegalArgumentException("correlation needs " + n + " rows");
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw new IllegalArgumentException("correlation needs " + n + " columns");
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment grad = arena.allocate(8L * Math.max(1, n), 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int k = lead.length;
            MemoryLayout[] layouts = new MemoryLayout[k + 6];
            Object[] values = new Object[k + 6];
            System.arraycopy(lead, 0, layouts, 0, k);
            System.arraycopy(leadValues, 0, values, 0, k);
            for (int i = k; i < k + 6; i++) layouts[i] = ValueLayout.ADDRESS;
            values[k] = value;
            values[k + 1] = stdDev;
            values[k + 2] = flat == null ? MemorySegment.NULL : flat;
            values[k + 3] = out;
            values[k + 4] = grad;
            values[k + 5] = detail;
            Native.call(arena, "rm_helmholtz_" + fn + "_propagate", layouts, values);
            double[] g = new double[n];
            for (int i = 0; i < n; i++) g[i] = grad.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
            int note = out.get(ValueLayout.JAVA_INT, 16);
            if ((note & 255) == 2) {
                throw new HelmholtzException(HelmholtzException.Kind.UNAVAILABLE, fn, Native.noteText(note));
            }
            List<String> warnings = List.of();
            if ((note & 255) == 1) {
                int position = (note >>> 8) - 1;
                warnings = List.of(position >= 0 && position < n
                    ? "near_limit: " + inputs[position] : "near_limit: seam");
            }
            Uncertain result = Uncertain.available(fn, out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8), g, warnings);
            if (!warnings.isEmpty()) LOG.log(System.Logger.Level.WARNING, result.toString());
            return result;
        }
    }
}
