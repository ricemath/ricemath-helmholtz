*> Measured-number (-U) calls of the water functions from COBOL: water_viscosity,
*> water_viscosity_enhanced, water_conductivity, water_conductivity_enhanced,
*> sublimation_pressure and melting_pressure. Each result line shows the function, the case
*> number, the first input and its std_dev, plain status, status, value check, value, std_dev,
*> the gradient (all entries) and the note. The correlation argument is a null pointer
*> (identity) or a row-major table; the exact arguments (ice) stay plain.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAINW.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmconst.cpy".
COPY "rmstruct.cpy".
COPY "rmuncert.cpy".
01 FN-TABLE.
   05 FN-NAME PIC X(28) OCCURS 6.
01 V-LIST.
   05 V-ITEM COMP-2 OCCURS 7.
01 S-LIST.
   05 S-ITEM COMP-2 OCCURS 7.
01 GRAD-LIST.
   05 GRAD-ITEM COMP-2 OCCURS 7.
01 PLAIN-VALUE COMP-2.
01 CORR-TABLE.
   05 CORR-ITEM COMP-2 OCCURS 49.
01 CORR-PTR USAGE POINTER VALUE NULL.
01 NIN BINARY-LONG.
01 GI BINARY-LONG.
01 CI BINARY-LONG.
01 CJ BINARY-LONG.
01 CK BINARY-LONG.
01 FI PIC 99.
01 CASE-ID PIC 99 VALUE 0.
01 ICE-CODE BINARY-LONG VALUE 0.
01 PLAIN-RC BINARY-LONG.
01 RC BINARY-LONG.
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
    MOVE "water_viscosity" TO FN-NAME(1)
    MOVE "water_viscosity_enhanced" TO FN-NAME(2)
    MOVE "water_conductivity" TO FN-NAME(3)
    MOVE "water_conductivity_enhanced" TO FN-NAME(4)
    MOVE "sublimation_pressure" TO FN-NAME(5)
    MOVE "melting_pressure" TO FN-NAME(6)
    *> viscosity (t, rho): uncertain, exact, negative std_dev, near the density limit,
    *> a nominal value out of range (plain error), correlated inputs.
    MOVE 1 TO FI MOVE 2 TO NIN
    MOVE 400.0 TO V-ITEM(1) MOVE 900.0 TO V-ITEM(2)
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    PERFORM RUN-CASE
    MOVE 0.0 TO S-ITEM(1) MOVE 0.0 TO S-ITEM(2)
    PERFORM RUN-CASE
    MOVE -1.0 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    PERFORM RUN-CASE
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    MOVE 1.0 TO V-ITEM(2)
    PERFORM RUN-CASE
    MOVE 900.0 TO V-ITEM(2)
    MOVE 10.0 TO V-ITEM(1)
    PERFORM RUN-CASE
    MOVE 400.0 TO V-ITEM(1)
    PERFORM RUN-CORRELATED
    *> viscosity enhanced (t, rho, drho_dp, drho_dp_ref)
    MOVE 2 TO FI MOVE 4 TO NIN
    MOVE 400.0 TO V-ITEM(1) MOVE 900.0 TO V-ITEM(2)
    MOVE 1.0E-6 TO V-ITEM(3) MOVE 1.0E-7 TO V-ITEM(4)
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    MOVE 1.0E-8 TO S-ITEM(3) MOVE 1.0E-9 TO S-ITEM(4)
    PERFORM RUN-CASE
    PERFORM RUN-CORRELATED
    MOVE 0.0 TO S-ITEM(1) MOVE 0.0 TO S-ITEM(2)
    MOVE 0.0 TO S-ITEM(3) MOVE 0.0 TO S-ITEM(4)
    PERFORM RUN-CASE
    MOVE -1.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    *> conductivity (t, rho)
    MOVE 3 TO FI MOVE 2 TO NIN
    MOVE 400.0 TO V-ITEM(1) MOVE 900.0 TO V-ITEM(2)
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    PERFORM RUN-CASE
    MOVE 0.0 TO S-ITEM(1) MOVE 0.0 TO S-ITEM(2)
    PERFORM RUN-CASE
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    MOVE 1.0 TO V-ITEM(2)
    PERFORM RUN-CASE
    MOVE 900.0 TO V-ITEM(2)
    PERFORM RUN-CORRELATED
    MOVE -1.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 0.5 TO S-ITEM(1) MOVE 10.0 TO V-ITEM(1)
    PERFORM RUN-CASE
    *> conductivity enhanced (t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref)
    MOVE 4 TO FI MOVE 7 TO NIN
    MOVE 400.0 TO V-ITEM(1) MOVE 900.0 TO V-ITEM(2)
    MOVE 4200.0 TO V-ITEM(3) MOVE 3800.0 TO V-ITEM(4)
    MOVE 2.5E-4 TO V-ITEM(5) MOVE 1.0E-6 TO V-ITEM(6) MOVE 1.0E-7 TO V-ITEM(7)
    MOVE 0.5 TO S-ITEM(1) MOVE 2.0 TO S-ITEM(2)
    MOVE 10.0 TO S-ITEM(3) MOVE 10.0 TO S-ITEM(4)
    MOVE 1.0E-6 TO S-ITEM(5) MOVE 1.0E-8 TO S-ITEM(6) MOVE 1.0E-9 TO S-ITEM(7)
    PERFORM RUN-CASE
    PERFORM RUN-CORRELATED
    PERFORM VARYING GI FROM 1 BY 1 UNTIL GI > 7
        MOVE 0.0 TO S-ITEM(GI)
    END-PERFORM
    PERFORM RUN-CASE
    MOVE -1.0 TO S-ITEM(7)
    PERFORM RUN-CASE
    *> sublimation pressure (t): the reference inputs, exact, negative, near limit, range error.
    MOVE 5 TO FI MOVE 1 TO NIN
    PERFORM VARYING CI FROM 1 BY 1 UNTIL CI > 3
        EVALUATE CI
            WHEN 1 MOVE 60.0 TO V-ITEM(1)
            WHEN 2 MOVE 150.0 TO V-ITEM(1)
            WHEN 3 MOVE 230.0 TO V-ITEM(1)
        END-EVALUATE
        MOVE 0.5 TO S-ITEM(1)
        PERFORM RUN-CASE
        MOVE 2.0 TO S-ITEM(1)
        PERFORM RUN-CASE
    END-PERFORM
    MOVE 230.0 TO V-ITEM(1) MOVE 0.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE -1.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 273.0 TO V-ITEM(1) MOVE 0.5 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 300.0 TO V-ITEM(1)
    PERFORM RUN-CASE
    *> melting pressure (ice, t): ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII.
    MOVE 6 TO FI MOVE 1 TO NIN
    MOVE 0 TO ICE-CODE
    MOVE 255.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 260.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 270.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 1 TO ICE-CODE
    MOVE 252.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 254.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 256.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 2 TO ICE-CODE
    MOVE 258.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 265.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 273.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 3 TO ICE-CODE
    MOVE 280.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 300.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 350.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 4 TO ICE-CODE
    MOVE 360.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 400.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 700.0 TO V-ITEM(1) PERFORM RUN-PAIR
    MOVE 0 TO ICE-CODE
    MOVE 260.0 TO V-ITEM(1) MOVE 0.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE -1.0 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 251.2 TO V-ITEM(1) MOVE 0.5 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 200.0 TO V-ITEM(1)
    PERFORM RUN-CASE
    MOVE 2 TO NOTE-IN
    PERFORM SHOW-NOTE-TEXT
    DISPLAY "text-unavailable " NOTE-SHOWN(1:NOTE-LEN)
    DISPLAY "COBOL UNCERTAIN WATER DONE"
    STOP RUN.

*> Two rows for one input: std_dev 0.5 and 2.0.
RUN-PAIR.
    MOVE 0.5 TO S-ITEM(1)
    PERFORM RUN-CASE
    MOVE 2.0 TO S-ITEM(1)
    PERFORM RUN-CASE.

*> The inputs of the first call with a correlation of 0.5 between input 1 and input 2.
*> The case prints "corr" in place of the plain-status text so the test can find it.
RUN-CORRELATED.
    MOVE 0 TO CORR-ITEM(1)
    PERFORM VARYING CI FROM 1 BY 1 UNTIL CI > NIN
        PERFORM VARYING CJ FROM 1 BY 1 UNTIL CJ > NIN
            COMPUTE CK = (CI - 1) * NIN + CJ
            IF CI = CJ
                MOVE 1.0 TO CORR-ITEM(CK)
            ELSE
                MOVE 0.0 TO CORR-ITEM(CK)
            END-IF
        END-PERFORM
    END-PERFORM
    MOVE 0.5 TO CORR-ITEM(2)
    COMPUTE CK = NIN + 1
    MOVE 0.5 TO CORR-ITEM(CK)
    SET CORR-PTR TO ADDRESS OF CORR-TABLE
    PERFORM RUN-CASE
    SET CORR-PTR TO NULL.

RUN-CASE.
    ADD 1 TO CASE-ID
    INITIALIZE RM-HELMHOLTZ-ERROR-DETAIL
    MOVE 0 TO PLAIN-VALUE
    PERFORM CALL-PLAIN
    INITIALIZE RM-HELMHOLTZ-ERROR-DETAIL
    INITIALIZE RM-MEASURED-OUT
    PERFORM VARYING GI FROM 1 BY 1 UNTIL GI > 7
        MOVE 0 TO GRAD-ITEM(GI)
    END-PERFORM
    PERFORM CALL-U
    MOVE RC TO RC-EDIT
    MOVE PLAIN-RC TO PRC-EDIT
    DISPLAY FN-NAME(FI) " case " CASE-ID " ice " ICE-CODE " t " V-ITEM(1) " u " S-ITEM(1)
        " plain-status" PRC-EDIT " status" RC-EDIT WITH NO ADVANCING
    IF CORR-PTR NOT = NULL
        DISPLAY " correlated" WITH NO ADVANCING
    END-IF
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
                RM-MEASURED-OUT-STD-DEV " grad" WITH NO ADVANCING
            PERFORM VARYING GI FROM 1 BY 1 UNTIL GI > NIN
                DISPLAY " " GRAD-ITEM(GI) WITH NO ADVANCING
            END-PERFORM
            DISPLAY " note " NOTE-SHOWN(1:NOTE-LEN) WITH NO ADVANCING
            *> The note is kind + 256 * (input position + 1); position 1 is t.
            IF RM-MEASURED-OUT-NOTE >= 256
                DISPLAY " (input " RM-MEASURED-OUT-NOTE ")"
            ELSE
                DISPLAY " "
            END-IF
        END-IF
    END-IF.

CALL-PLAIN.
    EVALUATE FI
        WHEN 1
            CALL "rm_helmholtz_water_viscosity" USING
                BY VALUE V-ITEM(1) BY VALUE V-ITEM(2)
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 2
            CALL "rm_helmholtz_water_viscosity_enhanced" USING
                BY VALUE V-ITEM(1) BY VALUE V-ITEM(2)
                BY VALUE V-ITEM(3) BY VALUE V-ITEM(4)
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 3
            CALL "rm_helmholtz_water_conductivity" USING
                BY VALUE V-ITEM(1) BY VALUE V-ITEM(2)
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 4
            MOVE V-ITEM(3) TO RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL-CP
            MOVE V-ITEM(4) TO RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL-CV
            MOVE V-ITEM(5) TO RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL-VISCOSITY
            MOVE V-ITEM(6) TO RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL-DRHO-DP
            MOVE V-ITEM(7) TO RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL-DRHO-DP-REF
            CALL "rm_helmholtz_water_conductivity_enhanced" USING
                BY VALUE V-ITEM(1) BY VALUE V-ITEM(2)
                BY REFERENCE RM-HELMHOLTZ-WATER-CONDUCTIVITY-CRITICAL
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 5
            CALL "rm_helmholtz_sublimation_pressure" USING
                BY VALUE V-ITEM(1)
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
        WHEN 6
            CALL "rm_helmholtz_melting_pressure" USING
                BY VALUE ICE-CODE BY VALUE V-ITEM(1)
                BY REFERENCE PLAIN-VALUE BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING PLAIN-RC
    END-EVALUATE.

CALL-U.
    EVALUATE FI
        WHEN 1
            CALL "rm_helmholtz_water_viscosity_propagate" USING
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 2
            CALL "rm_helmholtz_water_viscosity_enhanced_propagate" USING
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 3
            CALL "rm_helmholtz_water_conductivity_propagate" USING
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 4
            CALL "rm_helmholtz_water_conductivity_enhanced_propagate" USING
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 5
            CALL "rm_helmholtz_sublimation_pressure_propagate" USING
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
        WHEN 6
            CALL "rm_helmholtz_melting_pressure_propagate" USING
                BY VALUE ICE-CODE
                BY REFERENCE V-LIST BY REFERENCE S-LIST BY VALUE CORR-PTR
                BY REFERENCE RM-MEASURED-OUT BY REFERENCE GRAD-LIST
                BY REFERENCE RM-HELMHOLTZ-ERROR-DETAIL
                RETURNING RC
    END-EVALUATE.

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
