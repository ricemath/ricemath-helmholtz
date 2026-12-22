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
        /** Unrecognized native error. */ UNKNOWN_ERROR;
        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    private final Kind kind;
    private final int position;
    private final int set;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;
    private final String field;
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
    /** @return error category */
    public Kind kind() { return kind; }
    /** @return zero-based C argument position, or -1 when absent */
    public int position() { return position; }
    /** @return bit mask identifying populated optional fields */
    public int set() { return set; }
    /** @return expected count, interpreted as unsigned */
    public long expected() { return expected; }
    /** @return found count, interpreted as unsigned */
    public long found() { return found; }
    /** @return element index, interpreted as unsigned */
    public long index() { return index; }
    /** @return expected scalar value */
    public double expectedValue() { return expectedValue; }
    /** @return found scalar value */
    public double foundValue() { return foundValue; }
    /** @return core field name */
    public String field() { return field; }
    /** @return rejection reason */
    public String reason() { return reason; }
}
