>>SOURCE FORMAT FREE
*> Tests the C functions that the replay stream does not cover. It reads the reference files of
*> tests/data/ in place (double-precision files only), calls the C library and compares each result
*> with the column o at the bound k * scale * eps of the Rust test. A row with an error must give a
*> status of kind invalid_input and name the argument of the row. The directory is named by the
*> environment variable RICEMATH_UNITARY_DATA.
IDENTIFICATION DIVISION.
PROGRAM-ID. FUNCTIONS.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REFS ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD REFS.
01 REF-LINE PIC X(16384).
WORKING-STORAGE SECTION.
COPY RMUSTAT.
COPY RMUTYPES.
01 WS-DIR PIC X(400).
01 WS-PATH PIC X(512).
01 WS-FS PIC XX.
01 TAB-CHAR PIC X VALUE X"09".
01 FILE-NAMES.
   05 FILLER PIC X(20) VALUE "canonical_fidelity".
   05 FILLER PIC X(20) VALUE "ent_power".
   05 FILLER PIC X(20) VALUE "weyl_class".
   05 FILLER PIC X(20) VALUE "diamond".
   05 FILLER PIC X(20) VALUE "operator_schmidt".
   05 FILLER PIC X(20) VALUE "synthesis".
   05 FILLER PIC X(20) VALUE "weyl_mirror".
   05 FILLER PIC X(20) VALUE "euler_other".
   05 FILLER PIC X(20) VALUE "euler_sx".
   05 FILLER PIC X(20) VALUE "gates2".
01 FILE-TABLE REDEFINES FILE-NAMES.
   05 FILE-NAME PIC X(20) OCCURS 10.
*> The 30 functions of this test, with the number of rows that passed and of error rows.
01 FUNC-NAMES.
   05 FILLER PIC X(36) VALUE "canonical_average_gate_infidelity".
   05 FILLER PIC X(36) VALUE "canonical_overlap".
   05 FILLER PIC X(36) VALUE "canonical_process_fidelity".
   05 FILLER PIC X(36) VALUE "cnot_count".
   05 FILLER PIC X(36) VALUE "cnot_count_from_weyl".
   05 FILLER PIC X(36) VALUE "controlled".
   05 FILLER PIC X(36) VALUE "cphase".
   05 FILLER PIC X(36) VALUE "diamond_distance_from_phases".
   05 FILLER PIC X(36) VALUE "diamond_distance_one_qubit".
   05 FILLER PIC X(36) VALUE "entangling_power".
   05 FILLER PIC X(36) VALUE "entangling_power_from_weyl".
   05 FILLER PIC X(36) VALUE "fsim".
   05 FILLER PIC X(36) VALUE "is_perfect_entangler".
   05 FILLER PIC X(36) VALUE "locally_equivalent".
   05 FILLER PIC X(36) VALUE "mirror_from_weyl".
   05 FILLER PIC X(36) VALUE "mirror_weyl_coordinates".
   05 FILLER PIC X(36) VALUE "operator_entanglement".
   05 FILLER PIC X(36) VALUE "operator_entanglement_from_weyl".
   05 FILLER PIC X(36) VALUE "operator_schmidt_from_weyl".
   05 FILLER PIC X(36) VALUE "psx_angles".
   05 FILLER PIC X(36) VALUE "rxx".
   05 FILLER PIC X(36) VALUE "ryy".
   05 FILLER PIC X(36) VALUE "rzz".
   05 FILLER PIC X(36) VALUE "synthesize".
   05 FILLER PIC X(36) VALUE "three_cnot_angles".
   05 FILLER PIC X(36) VALUE "three_cnot_circuit".
   05 FILLER PIC X(36) VALUE "xyx_angles".
   05 FILLER PIC X(36) VALUE "xzx_angles".
   05 FILLER PIC X(36) VALUE "yzy_angles".
   05 FILLER PIC X(36) VALUE "zsx_angles".
01 FUNC-TABLE REDEFINES FUNC-NAMES.
   05 FUNC-NAME PIC X(36) OCCURS 30.
01 FUNC-COUNTS.
   05 OK-COUNT BINARY-LONG OCCURS 30 VALUE 0.
   05 ERR-COUNT BINARY-LONG OCCURS 30 VALUE 0.
01 FIELDS.
   05 F PIC X(8192) OCCURS 12.
01 SRC PIC X(8192).
01 TOK PIC X(64).
01 TOK2 PIC X(66).
01 SCAN-FMT PIC X(4) VALUE Z"%lf".
01 PL-GRP.
   05 PD COMP-2 OCCURS 80.
01 PL-BYTES REDEFINES PL-GRP.
   05 PB PIC X(8) OCCURS 80.
01 A-GRP.
   05 AD COMP-2 OCCURS 80.
01 O-GRP.
   05 OD COMP-2 OCCURS 80.
01 S-GRP.
   05 SCD COMP-2 OCCURS 80.
01 K-GRP.
   05 KD COMP-2 OCCURS 80.
01 R-GRP.
   05 RDV COMP-2 OCCURS 80.
01 R-INT-GRP REDEFINES R-GRP.
   05 RINT BINARY-LONG.
01 HEADERS.
   05 HN PIC X(20) OCCURS 12.
01 COL-IDX.
   05 C-FUNC BINARY-LONG.
   05 C-ARGS BINARY-LONG.
   05 C-ERR BINARY-LONG.
   05 C-O BINARY-LONG.
   05 C-SCALE BINARY-LONG.
   05 C-K BINARY-LONG.
   05 C-TOL BINARY-LONG.
01 NAME PIC X(40).
01 ERRTEXT PIC X(80).
01 WANT-NAME PIC X(40).
01 ST BINARY-LONG.
01 KIND BINARY-LONG.
01 N BINARY-LONG.
01 NA BINARY-LONG.
01 NOO BINARY-LONG.
01 NS BINARY-LONG.
01 NK BINARY-LONG.
01 NOUT BINARY-LONG.
01 OFS BINARY-LONG.
01 I BINARY-LONG.
01 J BINARY-LONG.
01 FI BINARY-LONG.
01 PTR BINARY-LONG.
01 FDX BINARY-LONG.
01 LEN-U BINARY-DOUBLE UNSIGNED.
01 TOL COMP-2.
01 EPS COMP-2.
01 DIFF COMP-2.
01 BOUND COMP-2.
01 IS-INT PIC X.
01 WANT-INT BINARY-LONG.
01 ROWS-OK BINARY-LONG VALUE 0.
01 ROWS-ERR BINARY-LONG VALUE 0.
01 ROWS-BAD BINARY-LONG VALUE 0.
01 DONE-FLAG PIC X.
01 BAD-FLAG PIC X.
01 SHOWN PIC -9.9999999999.
PROCEDURE DIVISION.
MAIN.
    COMPUTE EPS = 2 ** -52
    ACCEPT WS-DIR FROM ENVIRONMENT "RICEMATH_UNITARY_DATA"
    IF WS-DIR = SPACES
        DISPLAY "functions: RICEMATH_UNITARY_DATA is not set"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM VARYING FI FROM 1 BY 1 UNTIL FI > 10
        MOVE SPACES TO WS-PATH
        STRING FUNCTION TRIM(WS-DIR) "/" FUNCTION TRIM(FILE-NAME(FI)) ".tsv"
            DELIMITED BY SIZE INTO WS-PATH
        PERFORM ONE-FILE
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 30
        IF OK-COUNT(I) = 0
            DISPLAY "functions: no passing row for " FUNCTION TRIM(FUNC-NAME(I))
            ADD 1 TO ROWS-BAD
        END-IF
    END-PERFORM
    DISPLAY "functions: rows passed " ROWS-OK ", error rows " ROWS-ERR ", bad " ROWS-BAD
    *> A CALL without RETURNING sets RETURN-CODE: clear it before the verdict.
    MOVE 0 TO RETURN-CODE
    IF ROWS-BAD > 0 OR ROWS-ERR = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-FILE.
    MOVE "N" TO DONE-FLAG
    MOVE 0 TO C-FUNC C-ARGS C-ERR C-O C-SCALE C-K C-TOL
    OPEN INPUT REFS
    IF WS-FS NOT = "00"
        DISPLAY "functions: cannot open " FUNCTION TRIM(WS-PATH)
        ADD 1 TO ROWS-BAD
        EXIT PARAGRAPH
    END-IF
    PERFORM UNTIL DONE-FLAG = "Y"
        READ REFS
            AT END MOVE "Y" TO DONE-FLAG
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE REFS.

ONE-LINE.
    IF REF-LINE(1:1) = "#" OR REF-LINE(1:1) = SPACE
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO FIELDS
    UNSTRING REF-LINE DELIMITED BY TAB-CHAR INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8)
        F(9) F(10) F(11) F(12)
    IF F(1)(1:8) = "function"
        PERFORM READ-HEADER
        EXIT PARAGRAPH
    END-IF
    MOVE FUNCTION TRIM(F(1)) TO NAME
    MOVE 0 TO FDX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 30
        IF FUNC-NAME(I) = NAME
            MOVE I TO FDX
        END-IF
    END-PERFORM
    IF FDX = 0
        EXIT PARAGRAPH
    END-IF
    MOVE F(C-ARGS) TO SRC
    PERFORM PARSE-LIST
    MOVE PL-GRP TO A-GRP
    MOVE N TO NA
    MOVE 0 TO TOL
    IF C-TOL > 0 AND F(C-TOL)(1:2) NOT = "- "
        MOVE F(C-TOL) TO SRC
        PERFORM PARSE-LIST
        MOVE PD(1) TO TOL
    END-IF
    MOVE LOW-VALUES TO R-GRP
    MOVE LOW-VALUES TO RM-ERROR-DETAIL
    MOVE "N" TO IS-INT
    PERFORM CALL-FUNCTION
    CALL "rm_unitary_error_kind" USING BY VALUE ST RETURNING KIND
    IF F(C-ERR)(1:1) NOT = "-"
        PERFORM CHECK-ERROR-ROW
    ELSE
        PERFORM CHECK-VALUE-ROW
    END-IF.

READ-HEADER.
    MOVE SPACES TO HEADERS
    UNSTRING REF-LINE DELIMITED BY TAB-CHAR INTO HN(1) HN(2) HN(3) HN(4) HN(5) HN(6) HN(7)
        HN(8) HN(9) HN(10) HN(11) HN(12)
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 12
        EVALUATE FUNCTION TRIM(HN(I))
            WHEN "args" MOVE I TO C-ARGS
            WHEN "error" MOVE I TO C-ERR
            WHEN "o" MOVE I TO C-O
            WHEN "scale" MOVE I TO C-SCALE
            WHEN "k" MOVE I TO C-K
            WHEN "tol" MOVE I TO C-TOL
        END-EVALUATE
    END-PERFORM.

CHECK-ERROR-ROW.
    ADD 1 TO ROWS-ERR
    ADD 1 TO ERR-COUNT(FDX)
    *> The column error reads InvalidInput:<argument>.
    IF F(C-ERR)(1:7) = "NoValue"
        IF KIND NOT = RM-UNITARY-NO-VALUE
            ADD 1 TO ROWS-BAD
            DISPLAY "functions: no value expected for " FUNCTION TRIM(NAME) " status " ST
        END-IF
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WANT-NAME
    MOVE F(C-ERR)(14:40) TO WANT-NAME
    INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF ST = RM-UNITARY-OK OR KIND NOT = RM-UNITARY-INVALID-INPUT
        OR FUNCTION TRIM(RM-DETAIL-FIELD) NOT = FUNCTION TRIM(WANT-NAME)
        ADD 1 TO ROWS-BAD
        DISPLAY "functions: error row not rejected as expected: " FUNCTION TRIM(NAME)
            " " FUNCTION TRIM(F(3)) " status " ST " kind " KIND " field "
            FUNCTION TRIM(RM-DETAIL-FIELD) " want " FUNCTION TRIM(WANT-NAME)
    END-IF.

CHECK-VALUE-ROW.
    MOVE "N" TO BAD-FLAG
    IF ST NOT = RM-UNITARY-OK
        DISPLAY "functions: status " ST " for " FUNCTION TRIM(NAME) " " FUNCTION TRIM(F(3))
        ADD 1 TO ROWS-BAD
        EXIT PARAGRAPH
    END-IF
    MOVE F(C-O) TO SRC
    PERFORM PARSE-LIST
    MOVE PL-GRP TO O-GRP
    MOVE N TO NOO
    IF IS-INT = "Y"
        COMPUTE WANT-INT = OD(1)
        IF RINT NOT = WANT-INT
            MOVE "Y" TO BAD-FLAG
        END-IF
    ELSE
        MOVE F(C-SCALE) TO SRC
        PERFORM PARSE-LIST
        MOVE PL-GRP TO S-GRP
        MOVE N TO NS
        MOVE F(C-K) TO SRC
        PERFORM PARSE-LIST
        MOVE PL-GRP TO K-GRP
        MOVE N TO NK
        MOVE 0 TO OFS
        MOVE NOO TO NOUT
        EVALUATE FUNCTION TRIM(NAME)
            WHEN "canonical_overlap" MOVE 2 TO NOUT
            WHEN "canonical_process_fidelity" MOVE 2 TO OFS MOVE 1 TO NOUT
            WHEN "canonical_average_gate_infidelity" MOVE 3 TO OFS MOVE 1 TO NOUT
        END-EVALUATE
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
            COMPUTE J = I + OFS
            IF J > NS MOVE NS TO J END-IF
            COMPUTE BOUND = KD(J) * SCD(J) * EPS
            COMPUTE DIFF = FUNCTION ABS(RDV(I) - OD(I + OFS))
            IF NOT (DIFF <= BOUND)
                MOVE "Y" TO BAD-FLAG
                MOVE RDV(I) TO SHOWN
                DISPLAY "functions: value " I " is " SHOWN " in " FUNCTION TRIM(NAME)
                    " " FUNCTION TRIM(F(3))
            END-IF
        END-PERFORM
    END-IF
    IF BAD-FLAG = "Y"
        ADD 1 TO ROWS-BAD
        DISPLAY "functions: result differs for " FUNCTION TRIM(NAME) " " FUNCTION TRIM(F(3))
    ELSE
        ADD 1 TO ROWS-OK
        ADD 1 TO OK-COUNT(FDX)
    END-IF.

CALL-FUNCTION.
    EVALUATE FUNCTION TRIM(NAME)
        WHEN "rxx"
            CALL "rm_unitary_rxx" USING BY VALUE AD(1) BY REFERENCE R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "ryy"
            CALL "rm_unitary_ryy" USING BY VALUE AD(1) BY REFERENCE R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "rzz"
            CALL "rm_unitary_rzz" USING BY VALUE AD(1) BY REFERENCE R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "cphase"
            CALL "rm_unitary_cphase" USING BY VALUE AD(1) BY REFERENCE R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "fsim"
            CALL "rm_unitary_fsim" USING BY VALUE AD(1) AD(2) BY REFERENCE R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "controlled"
            CALL "rm_unitary_controlled" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "canonical_overlap"
            CALL "rm_unitary_canonical_overlap" USING BY REFERENCE A-GRP A-GRP(25:)
                R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "canonical_process_fidelity"
            CALL "rm_unitary_canonical_process_fidelity" USING BY REFERENCE A-GRP
                A-GRP(25:) R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "canonical_average_gate_infidelity"
            CALL "rm_unitary_canonical_average_gate_infidelity" USING BY REFERENCE A-GRP
                A-GRP(25:) R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "three_cnot_angles"
            CALL "rm_unitary_three_cnot_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "three_cnot_circuit"
            CALL "rm_unitary_three_cnot_circuit" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "synthesize"
            CALL "rm_unitary_synthesize" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "mirror_from_weyl"
            CALL "rm_unitary_mirror_from_weyl" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "mirror_weyl_coordinates"
            CALL "rm_unitary_mirror_weyl_coordinates" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "cnot_count_from_weyl"
            MOVE "Y" TO IS-INT
            CALL "rm_unitary_cnot_count_from_weyl" USING BY REFERENCE A-GRP
                BY VALUE TOL BY REFERENCE R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "cnot_count"
            MOVE "Y" TO IS-INT
            CALL "rm_unitary_cnot_count" USING BY REFERENCE A-GRP
                BY VALUE TOL BY REFERENCE R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "is_perfect_entangler"
            MOVE "Y" TO IS-INT
            CALL "rm_unitary_is_perfect_entangler" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "locally_equivalent"
            MOVE "Y" TO IS-INT
            CALL "rm_unitary_locally_equivalent" USING BY REFERENCE A-GRP A-GRP(257:)
                BY VALUE AD(65) BY REFERENCE R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "entangling_power_from_weyl"
            CALL "rm_unitary_entangling_power_from_weyl" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "entangling_power"
            CALL "rm_unitary_entangling_power" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "operator_schmidt_from_weyl"
            CALL "rm_unitary_operator_schmidt_from_weyl" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "operator_entanglement_from_weyl"
            CALL "rm_unitary_operator_entanglement_from_weyl" USING BY REFERENCE A-GRP
                R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "operator_entanglement"
            CALL "rm_unitary_operator_entanglement" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "diamond_distance_one_qubit"
            CALL "rm_unitary_diamond_distance_one_qubit" USING BY REFERENCE A-GRP
                A-GRP(65:) R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "diamond_distance_from_phases"
            MOVE NA TO LEN-U
            CALL "rm_unitary_diamond_distance_from_phases" USING BY REFERENCE A-GRP
                BY VALUE LEN-U BY REFERENCE R-GRP RM-ERROR-DETAIL RETURNING ST
        WHEN "xyx_angles"
            CALL "rm_unitary_xyx_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "xzx_angles"
            CALL "rm_unitary_xzx_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "yzy_angles"
            CALL "rm_unitary_yzy_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "zsx_angles"
            CALL "rm_unitary_zsx_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
        WHEN "psx_angles"
            CALL "rm_unitary_psx_angles" USING BY REFERENCE A-GRP R-GRP
                RM-ERROR-DETAIL RETURNING ST
    END-EVALUATE.

*> Reads a list of decimal numbers separated by ";" from SRC into PD; N is the count. "-" is empty.
PARSE-LIST.
    MOVE 0 TO N
    MOVE LOW-VALUES TO PL-GRP
    IF SRC(1:1) = SPACE OR (SRC(1:1) = "-" AND SRC(2:1) = SPACE)
        EXIT PARAGRAPH
    END-IF
    MOVE 1 TO PTR
    PERFORM UNTIL PTR > 8000 OR SRC(PTR:1) = SPACE OR N >= 80
        MOVE SPACES TO TOK
        UNSTRING SRC DELIMITED BY ";" OR SPACE INTO TOK WITH POINTER PTR
        ADD 1 TO N
        *> sscanf of the C library reads the decimal text to the nearest double (also nan and inf).
        MOVE SPACES TO TOK2
        STRING FUNCTION TRIM(TOK) X"00" DELIMITED BY SIZE INTO TOK2
        CALL "sscanf" USING BY REFERENCE TOK2 SCAN-FMT PD(N)
    END-PERFORM.
