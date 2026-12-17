>>SOURCE FORMAT FREE
*> Smoke tests: a value that must come out exactly, and three inputs the C library rejects.
*> A rejected call must return a status; the process must go on.
IDENTIFICATION DIVISION.
PROGRAM-ID. SMOKE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMUSTAT.
COPY RMUTYPES.
01 ZERO-ANGLE COMP-2 VALUE 0.
01 BAD-ARRAY.
   05 BAD-V COMP-2 OCCURS 8 VALUE 0.
01 ONE-DOUBLE COMP-2.
01 NULL-PTR USAGE POINTER VALUE NULL.
01 STATUS-CODE BINARY-LONG.
01 KIND BINARY-LONG.
01 FAILURES BINARY-LONG VALUE 0.
01 DIM-ZERO BINARY-DOUBLE UNSIGNED VALUE 0.
01 LEN-ZERO BINARY-DOUBLE UNSIGNED VALUE 0.
PROCEDURE DIVISION.
MAIN.
    *> rx(0) is the identity: an exact property, not a fixture value.
    CALL "rm_unitary_rx" USING BY VALUE ZERO-ANGLE
        BY REFERENCE RM-MAT2 RM-ERROR-DETAIL RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RM-UNITARY-OK OR RM-MAT2-RE(1, 1) NOT = 1
       OR RM-MAT2-RE(2, 2) NOT = 1 OR RM-MAT2-IM(1, 1) NOT = 0
       OR RM-MAT2-RE(1, 2) NOT = 0
        DISPLAY "smoke: rx(0) is not the identity"
        ADD 1 TO FAILURES
    END-IF
    *> A zero matrix is not unitary: status of kind invalid_input, position 0.
    MOVE LOW-VALUES TO RM-ERROR-DETAIL
    CALL "rm_unitary_zyz_angles" USING BY REFERENCE BAD-ARRAY RM-EULER-ANGLES
        RM-ERROR-DETAIL RETURNING STATUS-CODE
    CALL "rm_unitary_error_kind" USING BY VALUE STATUS-CODE RETURNING KIND
    IF STATUS-CODE = RM-UNITARY-OK OR KIND NOT = RM-UNITARY-INVALID-INPUT
        DISPLAY "smoke: a zero matrix was not rejected"
        ADD 1 TO FAILURES
    END-IF
    *> Dimension 0 is outside 1 to 16.
    CALL "rm_unitary_unitarity_defect" USING BY VALUE DIM-ZERO
        BY REFERENCE BAD-ARRAY BY VALUE LEN-ZERO
        BY REFERENCE ONE-DOUBLE RM-ERROR-DETAIL RETURNING STATUS-CODE
    IF STATUS-CODE = RM-UNITARY-OK
        DISPLAY "smoke: dimension 0 was not rejected"
        ADD 1 TO FAILURES
    END-IF
    *> A null output pointer is kind 3.
    CALL "rm_unitary_rx" USING BY VALUE ZERO-ANGLE BY VALUE NULL-PTR
        BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-CODE
    CALL "rm_unitary_error_kind" USING BY VALUE STATUS-CODE RETURNING KIND
    IF KIND NOT = RM-UNITARY-NULL-POINTER
        DISPLAY "smoke: a null pointer was not rejected"
        ADD 1 TO FAILURES
    END-IF
    IF FAILURES > 0
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "smoke: passed"
    END-IF
    STOP RUN.
