package com.ricemath.helmholtz;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A rejected native call, including its caller-owned C error detail. */
public final class HelmholtzException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Error categories defined by the C interface. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid model or scalar input. */ INVALID_INPUT,
        /** No finite, stable result exists. */ NO_VALUE,
        /** Iteration limit reached. */ NO_CONVERGENCE,
        /** Required native pointer was null. */ NULL_POINTER,
        /** Native panic was contained. */ PANIC,
        /** Unrecognized native error. */ UNKNOWN_ERROR,
        /** Standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** Correlation table is not valid. */ BAD_CORRELATION,
        /** Requested output is unavailable. */ UNAVAILABLE;
        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** Stored kind detail. */
    private final Kind kind;
    /** Stored position detail. */
    private final int position;
    /** Stored set detail. */
    private final int set;
    /** Stored expected detail. */
    private final long expected;
    /** Stored found detail. */
    private final long found;
    /** Stored index detail. */
    private final long index;
    /** Stored expectedValue detail. */
    private final double expectedValue;
    /** Stored foundValue detail. */
    private final double foundValue;
    /** Stored field detail. */
    private final String field;
    /** Stored reason detail. */
    private final String reason;

    HelmholtzException(int code, MemorySegment d) {
        super(Kind.fromCode(code) + ": " + d.asSlice(48, 32).getString(0) + ": "
              + d.asSlice(80, 128).getString(0));
        kind = Kind.fromCode(code);
        position = (code >>> 8) - 1;
        set = d.get(ValueLayout.JAVA_INT, 4);
        expected = d.get(ValueLayout.JAVA_LONG, 8);
        found = d.get(ValueLayout.JAVA_LONG, 16);
        index = d.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = d.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = d.get(ValueLayout.JAVA_DOUBLE, 40);
        field = d.asSlice(48, 32).getString(0);
        reason = d.asSlice(80, 128).getString(0);
    }
    /** Build an uncertainty error raised by the Java records.
     * @param kind error category
     * @param field input or output name
     * @param reason rejection reason
     */
    HelmholtzException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        position = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }
    /** Get error category.
     * @return error category
     */
    public Kind kind() { return kind; }
    /** Get zero-based C argument position, or -1 when absent.
     * @return zero-based C argument position, or -1 when absent
     */
    public int position() { return position; }
    /** Get bit mask identifying populated optional fields.
     * @return bit mask identifying populated optional fields
     */
    public int set() { return set; }
    /** Get expected count, interpreted as unsigned.
     * @return expected count, interpreted as unsigned
     */
    public long expected() { return expected; }
    /** Get found count, interpreted as unsigned.
     * @return found count, interpreted as unsigned
     */
    public long found() { return found; }
    /** Get element index, interpreted as unsigned.
     * @return element index, interpreted as unsigned
     */
    public long index() { return index; }
    /** Get expected scalar value.
     * @return expected scalar value
     */
    public double expectedValue() { return expectedValue; }
    /** Get found scalar value.
     * @return found scalar value
     */
    public double foundValue() { return foundValue; }
    /** Get core field name.
     * @return core field name
     */
    public String field() { return field; }
    /** Get rejection reason.
     * @return rejection reason
     */
    public String reason() { return reason; }
}
