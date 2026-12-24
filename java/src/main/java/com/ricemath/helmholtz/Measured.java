package com.ricemath.helmholtz;

/**
 * A measured input: a value with its standard deviation.
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new HelmholtzException(HelmholtzException.Kind.BAD_STD_DEV, "std_dev",
                "std_dev is negative, infinite or NaN");
        }
    }
    /**
     * Make an input with no uncertainty.
     * @param x the value
     * @return the value with zero standard deviation
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
