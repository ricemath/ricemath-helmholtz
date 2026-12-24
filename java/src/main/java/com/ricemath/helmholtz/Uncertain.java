package com.ricemath.helmholtz;

import java.util.List;

/**
 * One output of an uncertain call: a value, its standard deviation, the gradient,
 * warnings, or an unavailable output with its reason.
 */
public final class Uncertain {
    /** Output name. */
    private final String name;
    /** Value. */
    private final double value;
    /** Standard deviation. */
    private final double stdDev;
    /** Gradient with respect to the inputs. */
    private final double[] gradient;
    /** Warning texts. */
    private final List<String> warnings;
    /** Reason when unavailable, else null. */
    private final String reason;

    private Uncertain(String name, double value, double stdDev, double[] gradient,
                      List<String> warnings, String reason) {
        this.name = name;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.reason = reason;
    }
    /**
     * Make an available result.
     * @param name output name
     * @param value value
     * @param stdDev standard deviation
     * @param gradient gradient with respect to the inputs
     * @param warnings warning texts, each with its input name
     * @return the result
     */
    public static Uncertain available(String name, double value, double stdDev,
                                      double[] gradient, List<String> warnings) {
        return new Uncertain(name, value, stdDev, gradient.clone(), List.copyOf(warnings), null);
    }
    /**
     * Make an unavailable output.
     * @param name output name
     * @param reason why it is unavailable
     * @return the result
     */
    public static Uncertain unavailable(String name, String reason) {
        return new Uncertain(name, Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }
    /** Tell whether the output has a value.
     * @return true when available */
    public boolean isAvailable() { return reason == null; }
    private void require() {
        if (reason != null) {
            throw new HelmholtzException(HelmholtzException.Kind.UNAVAILABLE, name, reason);
        }
    }
    /** Get the value.
     * @return value
     */
    public double value() { require(); return value; }
    /** Get the standard deviation.
     * @return standard deviation
     */
    public double stdDev() { require(); return stdDev; }
    /** Get a copy of the gradient.
     * @return gradient
     */
    public double[] gradient() { require(); return gradient.clone(); }
    /** Get the warnings.
     * @return warning texts
     */
    public List<String> warnings() { require(); return warnings; }
    @Override public String toString() {
        if (reason != null) return name + ": unavailable: " + reason;
        StringBuilder text = new StringBuilder(name + ": " + value + " +/- " + stdDev);
        for (String warning : warnings) text.append(" (warning: ").append(warning).append(')');
        return text.toString();
    }
}
