*> Given the reference files water_viscosity.tsv, water_conductivity.tsv and water_melting.tsv
*> (folder in RICEMATH_FIXTURES, read in place), when each row is run through the C library from
*> COBOL, then the result agrees at the relative tolerance of the row, and an invalid input gives
*> status 1 (invalid input) and leaves the output unchanged.
IDENTIFICATION DIVISION.
PROGRAM-ID. WATER.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT TSV ASSIGN TO TSV-PATH ORGANIZATION LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD TSV.
01 TSV-LINE PIC X(1024).
WORKING-STORAGE SECTION.
COPY "rmconst.cpy".
COPY "rmstruct.cpy".
01 DIR PIC X(512).
01 TSV-PATH PIC X(600).
01 AT-END PIC 9.
01 F-TABLE.
   05 F PIC X(64) OCCURS 14.
01 FN PIC X(32).
01 ICE-NAME PIC X(8).
01 ICE-CODE BINARY-LONG.
01 T-IN COMP-2.
01 RHO-IN COMP-2.
01 DRHO COMP-2.
01 DRHO-REF COMP-2.
01 WANT COMP-2.
01 TOL COMP-2.
01 GOT COMP-2.
01 DIFF COMP-2.
01 RC BINARY-LONG.
01 CRIT.
   05 CR-CP COMP-2.
   05 CR-CV COMP-2.
   05 CR-VISC COMP-2.
   05 CR-DRHO COMP-2.
   05 CR-DRHO-REF COMP-2.
01 RANGE.
   05 RANGE-LO COMP-2.
   05 RANGE-HI COMP-2.
01 RANGE-IDX COMP-2.
01 ROWS-DONE PIC 9(6) VALUE 0.
01 ROWS-BAD PIC 9(6) VALUE 0.
01 ROWS-SHOW PIC Z(5)9.
01 BAD-SHOW PIC Z(5)9.
PROCEDURE DIVISION.
MAIN-PARA.
    ACCEPT DIR FROM ENVIRONMENT "RICEMATH_FIXTURES"
    IF DIR = SPACES
        DISPLAY "water: RICEMATH_FIXTURES must name the reference data folder"
        MOVE 2 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM RUN-FILE-VISC
    PERFORM RUN-FILE-COND
    PERFORM RUN-FILE-MELT
    PERFORM INVALID-INPUTS
    IF ROWS-DONE < 100
        DISPLAY "water: too few rows"
        MOVE 2 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE ROWS-DONE TO ROWS-SHOW
    MOVE ROWS-BAD TO BAD-SHOW
    DISPLAY "COBOL water: " ROWS-SHOW " rows, " BAD-SHOW " failures"
    IF ROWS-BAD NOT = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

OPEN-FILE.
    OPEN INPUT TSV
    MOVE 0 TO AT-END.

NEXT-ROW.
    *> Read the next data line (skip comments and the header) and split it at tabs.
    PERFORM UNTIL AT-END = 1
        READ TSV
            AT END MOVE 1 TO AT-END
            NOT AT END
                IF TSV-LINE(1:1) NOT = "#" AND TSV-LINE(1:8) NOT = "function"
                   AND TSV-LINE NOT = SPACES
                    MOVE SPACES TO F-TABLE
                    UNSTRING TSV-LINE DELIMITED BY X"09" INTO
                        F(1) F(2) F(3) F(4) F(5) F(6) F(7)
                        F(8) F(9) F(10) F(11) F(12) F(13) F(14)
                    END-UNSTRING
                    EXIT PARAGRAPH
                END-IF
        END-READ
    END-PERFORM.

CHECK-ROW.
    ADD 1 TO ROWS-DONE
    IF RC NOT = 0
        ADD 1 TO ROWS-BAD
        DISPLAY "water: status " RC " for " FN " ice " ICE-NAME " t " T-IN
    ELSE
        COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
        IF NOT (DIFF <= TOL * FUNCTION ABS(WANT))
            ADD 1 TO ROWS-BAD
            DISPLAY "water: " FN " got " GOT " want " WANT
        END-IF
    END-IF.

RUN-FILE-VISC.
    MOVE SPACES TO TSV-PATH
    STRING FUNCTION TRIM(DIR) "/water_viscosity.tsv" DELIMITED BY SIZE INTO TSV-PATH
    PERFORM OPEN-FILE
    PERFORM NEXT-ROW
    PERFORM UNTIL AT-END = 1
        MOVE F(1) TO FN
        COMPUTE T-IN = FUNCTION NUMVAL-F(F(2))
        COMPUTE RHO-IN = FUNCTION NUMVAL-F(F(3))
        COMPUTE DRHO = FUNCTION NUMVAL-F(F(4))
        COMPUTE DRHO-REF = FUNCTION NUMVAL-F(F(5))
        COMPUTE WANT = FUNCTION NUMVAL-F(F(6))
        COMPUTE TOL = FUNCTION NUMVAL-F(F(8))
        IF FUNCTION TRIM(FN) = "water_viscosity"
            CALL "rm_helmholtz_water_viscosity" USING
                BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE GOT
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
        ELSE
            CALL "rm_helmholtz_water_viscosity_enhanced" USING
                BY VALUE T-IN BY VALUE RHO-IN BY VALUE DRHO BY VALUE DRHO-REF
                BY REFERENCE GOT BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
        END-IF
        PERFORM CHECK-ROW
        PERFORM NEXT-ROW
    END-PERFORM
    CLOSE TSV.

RUN-FILE-COND.
    MOVE SPACES TO TSV-PATH
    STRING FUNCTION TRIM(DIR) "/water_conductivity.tsv" DELIMITED BY SIZE INTO TSV-PATH
    PERFORM OPEN-FILE
    PERFORM NEXT-ROW
    PERFORM UNTIL AT-END = 1
        MOVE F(1) TO FN
        COMPUTE T-IN = FUNCTION NUMVAL-F(F(2))
        COMPUTE RHO-IN = FUNCTION NUMVAL-F(F(3))
        COMPUTE CR-CP = FUNCTION NUMVAL-F(F(4))
        COMPUTE CR-CV = FUNCTION NUMVAL-F(F(5))
        COMPUTE CR-VISC = FUNCTION NUMVAL-F(F(6))
        COMPUTE CR-DRHO = FUNCTION NUMVAL-F(F(7))
        COMPUTE CR-DRHO-REF = FUNCTION NUMVAL-F(F(8))
        COMPUTE WANT = FUNCTION NUMVAL-F(F(9))
        COMPUTE TOL = FUNCTION NUMVAL-F(F(11))
        IF FUNCTION TRIM(FN) = "water_conductivity"
            CALL "rm_helmholtz_water_conductivity" USING
                BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE GOT
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
        ELSE
            CALL "rm_helmholtz_water_conductivity_enhanced" USING
                BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE CRIT
                BY REFERENCE GOT BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
        END-IF
        PERFORM CHECK-ROW
        PERFORM NEXT-ROW
    END-PERFORM
    CLOSE TSV.

RUN-FILE-MELT.
    MOVE SPACES TO TSV-PATH
    STRING FUNCTION TRIM(DIR) "/water_melting.tsv" DELIMITED BY SIZE INTO TSV-PATH
    PERFORM OPEN-FILE
    PERFORM NEXT-ROW
    PERFORM UNTIL AT-END = 1
        MOVE F(1) TO FN
        MOVE F(2) TO ICE-NAME
        EVALUATE FUNCTION TRIM(ICE-NAME)
            WHEN "Ih"  MOVE 0 TO ICE-CODE
            WHEN "III" MOVE 1 TO ICE-CODE
            WHEN "V"   MOVE 2 TO ICE-CODE
            WHEN "VI"  MOVE 3 TO ICE-CODE
            WHEN "VII" MOVE 4 TO ICE-CODE
            WHEN OTHER MOVE -1 TO ICE-CODE
        END-EVALUATE
        *> Invalid rows are tested in INVALID-INPUTS; rows with an error text are skipped here.
        IF F(4) = "-"
            COMPUTE T-IN = FUNCTION NUMVAL-F(F(3))
            COMPUTE WANT = FUNCTION NUMVAL-F(F(5))
            COMPUTE TOL = FUNCTION NUMVAL-F(F(6))
            PERFORM SNAP-TO-RANGE
            EVALUATE FUNCTION TRIM(FN)
                WHEN "melting_pressure"
                    CALL "rm_helmholtz_melting_pressure" USING
                        BY VALUE ICE-CODE BY VALUE T-IN BY REFERENCE GOT
                        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
                WHEN "sublimation_pressure"
                    CALL "rm_helmholtz_sublimation_pressure" USING
                        BY VALUE T-IN BY REFERENCE GOT
                        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
                WHEN OTHER
                    CALL "rm_helmholtz_melting_range" USING
                        BY VALUE ICE-CODE BY REFERENCE RANGE
                        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
                    IF T-IN > 0.5
                        MOVE RANGE-HI TO GOT
                    ELSE
                        MOVE RANGE-LO TO GOT
                    END-IF
            END-EVALUATE
            IF TOL < 1.0E-15
                MOVE 1.0E-15 TO TOL
            END-IF
            PERFORM CHECK-ROW
        END-IF
        PERFORM NEXT-ROW
    END-PERFORM
    CLOSE TSV.

SNAP-TO-RANGE.
    *> NUMVAL-F rounds a decimal text that is the exact edge of a range to a double that can be
    *> one unit outside it. Take the edge from melting_range when the text is within 1E-12 of it.
    IF ICE-CODE >= 0 AND FUNCTION TRIM(FN) = "melting_pressure"
        CALL "rm_helmholtz_melting_range" USING
            BY VALUE ICE-CODE BY REFERENCE RANGE
            BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
        IF FUNCTION ABS(T-IN - RANGE-LO) <= 1.0E-12 * RANGE-LO
            MOVE RANGE-LO TO T-IN
        END-IF
        IF FUNCTION ABS(T-IN - RANGE-HI) <= 1.0E-12 * RANGE-HI
            MOVE RANGE-HI TO T-IN
        END-IF
    END-IF.

INVALID-INPUTS.
    *> Each call leaves the output at its start value and returns status 1.
    *> Numeric literals do not pass as a double BY VALUE, so the inputs are fields.
    MOVE 7.5 TO GOT
    MOVE 3 TO ICE-CODE
    MOVE 356.0 TO T-IN
    MOVE 998.0 TO RHO-IN
    CALL "rm_helmholtz_melting_pressure" USING
        BY VALUE ICE-CODE BY VALUE T-IN BY REFERENCE GOT
        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-INVALID
    MOVE 300.0 TO T-IN
    CALL "rm_helmholtz_sublimation_pressure" USING
        BY VALUE T-IN BY REFERENCE GOT
        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-INVALID
    MOVE -1.0 TO T-IN
    CALL "rm_helmholtz_water_viscosity" USING
        BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE GOT
        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-INVALID
    CALL "rm_helmholtz_water_conductivity" USING
        BY VALUE T-IN BY VALUE RHO-IN BY REFERENCE GOT
        BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-INVALID.

CHECK-INVALID.
    ADD 1 TO ROWS-DONE
    *> The kind is in the low byte of the status; the input position is in the next byte.
    IF FUNCTION MOD(RC 256) NOT = RM-HELMHOLTZ-INVALID-INPUT OR GOT NOT = 7.5
        ADD 1 TO ROWS-BAD
        DISPLAY "water: invalid input not rejected, status " RC
    END-IF.
