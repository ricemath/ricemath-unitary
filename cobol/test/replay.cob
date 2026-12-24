>>SOURCE FORMAT FREE
*> Replays the double-precision rows of the C library result stream through the COBOL calls.
*> The stream is named by the environment variable RICEMATH_UNITARY_RESULTS (the gate makes it).
*> Each row must give the same status and the same result bits.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT RESULTS ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD RESULTS.
01 RES-LINE PIC X(65536).
WORKING-STORAGE SECTION.
COPY RMUSTAT.
COPY RMUTYPES.
01 WS-PATH PIC X(512).
01 WS-FS PIC XX.
01 TAB-CHAR PIC X VALUE X"09".
01 FIELDS.
   05 F PIC X(20000) OCCURS 8.
01 HEXS PIC X(16) VALUE "0123456789abcdef".
01 SRC PIC X(20000).
*> Tables of 8-byte cells: the bytes are the bits of a double (little endian).
01 TT.
   05 TB PIC X(8) OCCURS 1100.
01 XT.
   05 XB PIC X(8) OCCURS 1100.
01 XTD REDEFINES XT.
   05 XD COMP-2 OCCURS 1100.
01 WT.
   05 WB PIC X(8) OCCURS 1100.
01 GT.
   05 GB PIC X(8) OCCURS 1100.
01 NAME PIC X(40).
01 FN PIC X(64).
01 ST BINARY-LONG.
01 WANT-ST BINARY-LONG.
01 N BINARY-LONG.
01 NW BINARY-LONG.
01 NX BINARY-LONG.
01 P BINARY-LONG.
01 J BINARY-LONG.
01 K BINARY-LONG.
01 HI BINARY-LONG.
01 LO BINARY-LONG.
01 BV BINARY-LONG.
01 HCH PIC X.
01 DIM-D BINARY-DOUBLE UNSIGNED.
01 LEN-U BINARY-DOUBLE UNSIGNED.
01 VOFF BINARY-LONG.
01 ROWS-CHECKED BINARY-LONG VALUE 0.
01 ROWS-BAD BINARY-LONG VALUE 0.
01 ROWS-SKIPPED BINARY-LONG VALUE 0.
01 ROWS-ERROR BINARY-LONG VALUE 0.
01 DONE-FLAG PIC X VALUE "N".
01 SKIP-FLAG PIC X.
PROCEDURE DIVISION.
MAIN.
    ACCEPT WS-PATH FROM ENVIRONMENT "RICEMATH_UNITARY_RESULTS"
    IF WS-PATH = SPACES
        DISPLAY "replay: RICEMATH_UNITARY_RESULTS is not set"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    OPEN INPUT RESULTS
    IF WS-FS NOT = "00"
        DISPLAY "replay: cannot open the result stream"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL DONE-FLAG = "Y"
        READ RESULTS
            AT END MOVE "Y" TO DONE-FLAG
            NOT AT END PERFORM ONE-ROW
        END-READ
    END-PERFORM
    CLOSE RESULTS
    DISPLAY "replay: rows checked " ROWS-CHECKED ", with a status " ROWS-ERROR
        ", skipped " ROWS-SKIPPED ", bad " ROWS-BAD
    IF ROWS-BAD > 0 OR ROWS-CHECKED = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-ROW.
    IF RES-LINE(1:1) NOT = "R"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO FIELDS
    UNSTRING RES-LINE DELIMITED BY TAB-CHAR INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8)
    IF F(2)(1:3) NOT = "f64"
        EXIT PARAGRAPH
    END-IF
    MOVE F(3) TO NAME
    MOVE F(5) TO SRC
    PERFORM PARSE-LIST
    MOVE N TO NX
    MOVE TT TO XT
    MOVE F(7) TO SRC
    PERFORM PARSE-LIST
    MOVE N TO NW
    MOVE TT TO WT
    COMPUTE WANT-ST = FUNCTION NUMVAL(F(6))
    MOVE LOW-VALUES TO GT
    MOVE LOW-VALUES TO RM-ERROR-DETAIL
    MOVE "N" TO SKIP-FLAG
    PERFORM CALL-FUNCTION
    IF SKIP-FLAG = "Y"
        ADD 1 TO ROWS-SKIPPED
        EXIT PARAGRAPH
    END-IF
    ADD 1 TO ROWS-CHECKED
    IF WANT-ST NOT = 0
        ADD 1 TO ROWS-ERROR
    END-IF
    IF ST NOT = WANT-ST
        ADD 1 TO ROWS-BAD
        DISPLAY "replay: status differs for " FUNCTION TRIM(NAME) " " F(4)(1:20)
        EXIT PARAGRAPH
    END-IF
    IF ST = 0 AND NW > 0
        COMPUTE K = NW * 8
        IF GT(1:K) NOT = WT(1:K)
            ADD 1 TO ROWS-BAD
            DISPLAY "replay: bits differ for " FUNCTION TRIM(NAME) " " F(4)(1:20)
        END-IF
    END-IF.

CALL-FUNCTION.
    EVALUATE FUNCTION TRIM(NAME)
        WHEN "rx"
            CALL "rm_unitary_rx" USING BY VALUE XD(1) BY REFERENCE GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "ry"
            CALL "rm_unitary_ry" USING BY VALUE XD(1) BY REFERENCE GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "rz"
            CALL "rm_unitary_rz" USING BY VALUE XD(1) BY REFERENCE GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "u3"
            CALL "rm_unitary_u3" USING BY VALUE XD(1) XD(2) XD(3)
                BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "canonical_gate"
            CALL "rm_unitary_canonical_gate" USING BY VALUE XD(1) XD(2) XD(3)
                BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "kron"
            CALL "rm_unitary_kron" USING BY REFERENCE XT XT(65:) GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "zyz_angles"
            CALL "rm_unitary_zyz_angles" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "u3_angles"
            CALL "rm_unitary_u3_angles" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "zxz_angles"
            CALL "rm_unitary_zxz_angles" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "magic_basis"
            CALL "rm_unitary_magic_basis" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "from_magic_basis"
            CALL "rm_unitary_from_magic_basis" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "symmetric_unitary_eigen"
            CALL "rm_unitary_symmetric_unitary_eigen" USING BY REFERENCE XT GT
                RM-ERROR-DETAIL RETURNING ST
        WHEN "weyl_coordinates"
            CALL "rm_unitary_weyl_coordinates" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "makhlin_invariants"
            CALL "rm_unitary_makhlin_invariants" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "makhlin_from_weyl"
            CALL "rm_unitary_makhlin_from_weyl" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "kak_decompose"
            CALL "rm_unitary_kak_decompose" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "kron_factor"
            CALL "rm_unitary_kron_factor" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
        WHEN "special_unitary"
            CALL "rm_unitary_special_unitary" USING BY REFERENCE XT GT GT(257:)
                RM-ERROR-DETAIL RETURNING ST
        WHEN "unitarity_defect"
            PERFORM SIZES
            CALL "rm_unitary_unitarity_defect" USING BY VALUE DIM-D BY REFERENCE XT(17:)
                BY VALUE LEN-U BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "trace_overlap"
            PERFORM SIZES
            CALL "rm_unitary_trace_overlap" USING BY VALUE DIM-D BY REFERENCE XT(17:)
                BY VALUE LEN-U BY REFERENCE XT(VOFF:) BY VALUE LEN-U
                BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "process_fidelity"
            PERFORM SIZES
            CALL "rm_unitary_process_fidelity" USING BY VALUE DIM-D BY REFERENCE XT(17:)
                BY VALUE LEN-U BY REFERENCE XT(VOFF:) BY VALUE LEN-U
                BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "average_gate_fidelity"
            PERFORM SIZES
            CALL "rm_unitary_average_gate_fidelity" USING BY VALUE DIM-D
                BY REFERENCE XT(17:) BY VALUE LEN-U BY REFERENCE XT(VOFF:)
                BY VALUE LEN-U BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "average_gate_infidelity"
            PERFORM SIZES
            CALL "rm_unitary_average_gate_infidelity" USING BY VALUE DIM-D
                BY REFERENCE XT(17:) BY VALUE LEN-U BY REFERENCE XT(VOFF:)
                BY VALUE LEN-U BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "frobenius_distance"
            PERFORM SIZES
            CALL "rm_unitary_frobenius_distance" USING BY VALUE DIM-D
                BY REFERENCE XT(17:) BY VALUE LEN-U BY REFERENCE XT(VOFF:)
                BY VALUE LEN-U BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "phase_invariant_distance"
            PERFORM SIZES
            CALL "rm_unitary_phase_invariant_distance" USING BY VALUE DIM-D
                BY REFERENCE XT(17:) BY VALUE LEN-U BY REFERENCE XT(VOFF:)
                BY VALUE LEN-U BY REFERENCE GT RM-ERROR-DETAIL RETURNING ST
        WHEN "weyl_chamber"
            *> The stream holds the 10 doubles of theta, raw and c first: compare those 10.
            CALL "rm_unitary_weyl_chamber" USING BY REFERENCE XT GT RM-ERROR-DETAIL
                RETURNING ST
            IF NW > 10
                MOVE 10 TO NW
            END-IF
        WHEN OTHER
            MOVE "Y" TO SKIP-FLAG
    END-EVALUATE.

*> The stream gives d and the length of one matrix as doubles; the second matrix starts after the first.
SIZES.
    MOVE XD(1) TO DIM-D
    MOVE XD(2) TO LEN-U
    COMPUTE VOFF = 17 + 16 * LEN-U.

*> Reads a list of hex doubles (16 hex digits, comma between) from SRC into TT; N is the count.
PARSE-LIST.
    MOVE 0 TO N
    MOVE LOW-VALUES TO TT
    IF SRC(1:1) = "-" OR SRC(1:1) = SPACE
        EXIT PARAGRAPH
    END-IF
    MOVE 1 TO P
    PERFORM UNTIL P > 19984 OR SRC(P:1) = SPACE OR N >= 1100
        ADD 1 TO N
        PERFORM VARYING J FROM 0 BY 1 UNTIL J > 7
            MOVE SRC(P + 2 * J:1) TO HCH
            PERFORM HEX-VALUE
            MOVE K TO HI
            MOVE SRC(P + 2 * J + 1:1) TO HCH
            PERFORM HEX-VALUE
            MOVE K TO LO
            COMPUTE BV = HI * 16 + LO
            MOVE FUNCTION CHAR(BV + 1) TO TB(N)(8 - J:1)
        END-PERFORM
        ADD 17 TO P
    END-PERFORM.

HEX-VALUE.
    MOVE 0 TO K
    INSPECT HEXS TALLYING K FOR CHARACTERS BEFORE INITIAL HCH.
