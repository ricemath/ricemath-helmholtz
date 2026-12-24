# COBOL

Call the C library from GnuCOBOL 3 or later. The copybooks in `cobol/copybooks/` give the record
layouts and the constants; they are made by `tools/cobol/gen_copybooks.py`.

## Plain usage

Pass the arrays by reference and the numbers by value. The function returns a status; 0 is success.

```cobol
CALL "rm_helmholtz_ancillary_pressure" USING
    BY REFERENCE TERMS BY VALUE 3
    BY VALUE CRIT-T BY VALUE CRIT-P BY VALUE T-IN
    BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
    RETURNING PLAIN-RC
```

Build with `cobc -x -free -fstatic-call -I cobol/copybooks program.cob -lricemath_helmholtz_capi`.

## Optional uncertainty

Add `COPY "rmuncert.cpy".` and call the `_propagate` form of the same function. Each input is a
measured value and a standard deviation, in the plain argument order; the arrays go by reference.
Both calls side by side:

```cobol
*> plain
CALL "rm_helmholtz_ancillary_pressure" USING
    BY REFERENCE TERMS BY VALUE 3 BY VALUE CRIT-T BY VALUE CRIT-P
    BY VALUE T-IN BY REFERENCE PLAIN-VALUE
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING PLAIN-RC
*> with uncertainty
CALL "rm_helmholtz_ancillary_pressure_propagate" USING
    BY REFERENCE TERMS BY VALUE 3 BY VALUE CRIT-T BY VALUE CRIT-P
    BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
    BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
    BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
```

`CORR-PTR` is a null pointer (inputs independent) or the address of a row-major correlation
table. `GRAD` receives one gradient entry for each measured input. An input with a standard
deviation of 0 is exact. A negative, infinite or NaN deviation gives status 263 and the field
`std_dev`.

Read the note after a status of 0: `RM-MEASURED-OUT-NOTE` is 0, or a kind (1 near_limit, 2
unavailable) plus 256 times the input position. `rm_helmholtz_note_text` returns its static text.
See `cobol/examples/uncertain.cob`, which runs all eight ancillary functions and reads the notes.

Plain calls do not change: their signatures, types, errors and results are the same.
