*> Measured-number (-U) calls of the ancillary functions from COBOL. Each result line shows the
*> function, t, std_dev, plain status, status, value check, value, std_dev, gradient and the note.
*> The coefficient set is made up; it is not a real fluid. Arrays go by reference to the
*> _propagate functions; the correlation argument is a null pointer (identity) or a table.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmconst.cpy".
COPY "rmstruct.cpy".
COPY "rmuncert.cpy".
01 TERMS.
   05 TERM-ENTRY OCCURS 3.
      10 TERM-N COMP-2.
      10 TERM-T COMP-2.
01 CRIT-T COMP-2 VALUE 250.0.
01 CRIT-X COMP-2 VALUE 2.0E6.
01 T-LIST.
   05 T-ITEM COMP-2 OCCURS 10.
01 U-LIST.
   05 U-ITEM COMP-2 OCCURS 10.
01 FN-TABLE.
   05 FN-NAME PIC X(28) OCCURS 8.
01 T-IN COMP-2.
01 VAL-IN COMP-2.
01 SD-IN COMP-2.
01 GRAD COMP-2.
01 PLAIN-VALUE COMP-2.
01 CORR-TABLE.
   05 CORR-ITEM COMP-2 OCCURS 1.
01 CORR-PTR USAGE POINTER VALUE NULL.
01 SAVED-VALUE COMP-2.
01 SAVED-SD COMP-2.
01 PLAIN-RC BINARY-LONG.
01 RC BINARY-LONG.
01 FI PIC 99.
01 RI PIC 99.
01 RC-EDIT PIC -(5)9.
01 PRC-EDIT PIC -(5)9.
01 VALUE-CHECK PIC X(10).
01 NOTE-IN BINARY-LONG.
01 NOTE-PTR USAGE POINTER.
01 NOTE-LEN PIC 999.
01 NOTE-SHOWN PIC X(200).
LINKAGE SECTION.
01 NOTE-TEXT PIC X(200).
PROCEDURE DIVISION.
MAIN-PARA.
    MOVE -4.0 TO TERM-N(1)
    MOVE 1.5 TO TERM-T(1)
    MOVE 1.25 TO TERM-N(2)
    MOVE 2.5 TO TERM-T(2)
    MOVE 0.75 TO TERM-N(3)
    MOVE 1.75 TO TERM-T(3)
    MOVE "ancillary_pressure" TO FN-NAME(1)
    MOVE "ancillary_pressure_dt" TO FN-NAME(2)
    MOVE "ancillary_liquid_density" TO FN-NAME(3)
    MOVE "ancillary_liquid_density_dt" TO FN-NAME(4)
    MOVE "ancillary_vapor_density" TO FN-NAME(5)
    MOVE "ancillary_vapor_density_dt" TO FN-NAME(6)
    MOVE "surface_tension" TO FN-NAME(7)
    MOVE "surface_tension_dt" TO FN-NAME(8)
    MOVE 100.0 TO T-ITEM(1) MOVE 0.5 TO U-ITEM(1)
    MOVE 100.0 TO T-ITEM(2) MOVE 2.0 TO U-ITEM(2)
    MOVE 200.0 TO T-ITEM(3) MOVE 0.5 TO U-ITEM(3)
    MOVE 200.0 TO T-ITEM(4) MOVE 2.0 TO U-ITEM(4)
    MOVE 240.5 TO T-ITEM(5) MOVE 0.5 TO U-ITEM(5)
    MOVE 240.5 TO T-ITEM(6) MOVE 2.0 TO U-ITEM(6)
    MOVE 200.0 TO T-ITEM(7) MOVE 0.0 TO U-ITEM(7)
    MOVE 200.0 TO T-ITEM(8) MOVE -1.0 TO U-ITEM(8)
    MOVE 249.5 TO T-ITEM(9) MOVE 0.5 TO U-ITEM(9)
    MOVE 300.0 TO T-ITEM(10) MOVE 0.5 TO U-ITEM(10)
    PERFORM VARYING RI FROM 1 BY 1 UNTIL RI > 10
        PERFORM VARYING FI FROM 1 BY 1 UNTIL FI > 8
            MOVE T-ITEM(RI) TO T-IN VAL-IN
            MOVE U-ITEM(RI) TO SD-IN
            PERFORM ONE-ROW
        END-PERFORM
    END-PERFORM
    PERFORM CORRELATION-ROWS
    MOVE 2 TO NOTE-IN
    PERFORM SHOW-NOTE-TEXT
    DISPLAY "text-unavailable " NOTE-SHOWN(1:NOTE-LEN)
    MOVE 0 TO NOTE-IN
    PERFORM SHOW-NOTE-TEXT
    DISPLAY "text-none x" NOTE-SHOWN(1:NOTE-LEN) "x"
    DISPLAY "COBOL UNCERTAIN DONE"
    STOP RUN.

ONE-ROW.
    INITIALIZE RM-HELMHOLTZ-ERROR-DETAIL
    MOVE 0 TO PLAIN-VALUE
    PERFORM CALL-PLAIN
    INITIALIZE RM-HELMHOLTZ-ERROR-DETAIL
    INITIALIZE RM-MEASURED-OUT
    MOVE 0 TO GRAD
    PERFORM CALL-U
    MOVE RC TO RC-EDIT
    MOVE PLAIN-RC TO PRC-EDIT
    DISPLAY FN-NAME(FI) " " T-IN " " SD-IN " plain-status" PRC-EDIT
        " status" RC-EDIT WITH NO ADVANCING
    IF PLAIN-RC NOT = 0
        DISPLAY " plain-error"
    ELSE
        IF RC NOT = 0
            DISPLAY " error " FUNCTION TRIM(RM-HELMHOLTZ-ERROR-DETAIL-FIELD)
                ": " FUNCTION TRIM(RM-HELMHOLTZ-ERROR-DETAIL-REASON)
        ELSE
            IF PLAIN-VALUE = RM-MEASURED-OUT-VALUE
                MOVE "same-value" TO VALUE-CHECK
            ELSE
                MOVE "diff-value" TO VALUE-CHECK
            END-IF
            MOVE RM-MEASURED-OUT-NOTE TO NOTE-IN
            PERFORM SHOW-NOTE-TEXT
            DISPLAY " " VALUE-CHECK " " RM-MEASURED-OUT-VALUE " "
                RM-MEASURED-OUT-STD-DEV " " GRAD " note "
                NOTE-SHOWN(1:NOTE-LEN) WITH NO ADVANCING
            *> The note is kind + 256 * (input position + 1); position 1 is t.
            IF RM-MEASURED-OUT-NOTE >= 256
                DISPLAY " (input: t)"
            ELSE
                DISPLAY " "
            END-IF
        END-IF
    END-IF.

CALL-PLAIN.
    EVALUATE FI
        WHEN 1
            CALL "rm_helmholtz_ancillary_pressure" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 2
            CALL "rm_helmholtz_ancillary_pressure_dt" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 3
            CALL "rm_helmholtz_ancillary_liquid_density" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 4
            CALL "rm_helmholtz_ancillary_liquid_density_dt" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 5
            CALL "rm_helmholtz_ancillary_vapor_density" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 6
            CALL "rm_helmholtz_ancillary_vapor_density_dt" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 7
            CALL "rm_helmholtz_surface_tension" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 8
            CALL "rm_helmholtz_surface_tension_dt" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T
                BY VALUE T-IN
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
    END-EVALUATE.

CALL-U.
    EVALUATE FI
        WHEN 1
            CALL "rm_helmholtz_ancillary_pressure_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 2
            CALL "rm_helmholtz_ancillary_pressure_dt_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 3
            CALL "rm_helmholtz_ancillary_liquid_density_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 4
            CALL "rm_helmholtz_ancillary_liquid_density_dt_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 5
            CALL "rm_helmholtz_ancillary_vapor_density_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 6
            CALL "rm_helmholtz_ancillary_vapor_density_dt_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T BY VALUE CRIT-X
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 7
            CALL "rm_helmholtz_surface_tension_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 8
            CALL "rm_helmholtz_surface_tension_dt_propagate" USING
                BY REFERENCE TERMS BY VALUE 3
                BY VALUE CRIT-T
                BY REFERENCE VAL-IN BY REFERENCE SD-IN BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
    END-EVALUATE.

*> An explicit 1 x 1 identity table gives the same result as the omitted table.
CORRELATION-ROWS.
    MOVE 1 TO FI
    MOVE 200.0 TO T-IN VAL-IN
    MOVE 0.5 TO SD-IN
    PERFORM CALL-U
    MOVE RM-MEASURED-OUT-VALUE TO SAVED-VALUE
    MOVE RM-MEASURED-OUT-STD-DEV TO SAVED-SD
    MOVE 1.0 TO CORR-ITEM(1)
    SET CORR-PTR TO ADDRESS OF CORR-TABLE
    PERFORM CALL-U
    IF RC = 0 AND SAVED-VALUE = RM-MEASURED-OUT-VALUE
        AND SAVED-SD = RM-MEASURED-OUT-STD-DEV
        DISPLAY "correlation-same T"
    ELSE
        DISPLAY "correlation-same F"
    END-IF
    SET CORR-PTR TO NULL.

*> Reads the static text of NOTE-IN into NOTE-SHOWN; NOTE-LEN is its length, at least 1.
SHOW-NOTE-TEXT.
    MOVE SPACES TO NOTE-SHOWN
    CALL "rm_helmholtz_note_text" USING BY VALUE NOTE-IN RETURNING NOTE-PTR
    SET ADDRESS OF NOTE-TEXT TO NOTE-PTR
    MOVE 0 TO NOTE-LEN
    INSPECT NOTE-TEXT TALLYING NOTE-LEN FOR CHARACTERS BEFORE INITIAL X"00"
    IF NOTE-LEN = 0
        MOVE 1 TO NOTE-LEN
        MOVE SPACE TO NOTE-SHOWN
    ELSE
        MOVE NOTE-TEXT(1:NOTE-LEN) TO NOTE-SHOWN
    END-IF.
