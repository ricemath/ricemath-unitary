      * Structs of the C library, double precision (COMP-2).
      * Each 01 item has the byte layout of the C struct of the same name.
      * Matrices are row-major: RM-MAT2-M(row, column).
       01 RM-ERROR-DETAIL.
          05 RM-DETAIL-CODE BINARY-LONG.
          05 RM-DETAIL-SET BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE COMP-2.
          05 RM-DETAIL-FOUND-VALUE COMP-2.
          05 RM-DETAIL-FIELD PIC X(32).
          05 RM-DETAIL-REASON PIC X(128).
       01 RM-COMPLEX.
          05 RM-COMPLEX-RE COMP-2.
          05 RM-COMPLEX-IM COMP-2.
       01 RM-MAT2.
          05 RM-MAT2-ROW OCCURS 2.
             10 RM-MAT2-M OCCURS 2.
                15 RM-MAT2-RE COMP-2.
                15 RM-MAT2-IM COMP-2.
       01 RM-MAT4.
          05 RM-MAT4-ROW OCCURS 4.
             10 RM-MAT4-M OCCURS 4.
                15 RM-MAT4-RE COMP-2.
                15 RM-MAT4-IM COMP-2.
       01 RM-EULER-ANGLES.
          05 RM-EULER-THETA COMP-2.
          05 RM-EULER-PHI COMP-2.
          05 RM-EULER-LAMBDA COMP-2.
          05 RM-EULER-PHASE COMP-2.
       01 RM-SYMMETRIC-EIGEN.
          05 RM-EIGEN-PHASES COMP-2 OCCURS 4.
          05 RM-EIGEN-O-ROW OCCURS 4.
             10 RM-EIGEN-O COMP-2 OCCURS 4.
       01 RM-CHAMBER-MOVE.
          05 RM-MOVE-KIND BINARY-LONG.
          05 RM-MOVE-A BINARY-LONG.
          05 RM-MOVE-B BINARY-LONG.
       01 RM-CHAMBER-REDUCTION.
          05 RM-CHAMBER-THETA COMP-2 OCCURS 4.
          05 RM-CHAMBER-RAW COMP-2 OCCURS 3.
          05 RM-CHAMBER-C COMP-2 OCCURS 3.
          05 RM-CHAMBER-MOVES OCCURS 10.
             10 RM-CHAMBER-MOVE-KIND BINARY-LONG.
             10 RM-CHAMBER-MOVE-A BINARY-LONG.
             10 RM-CHAMBER-MOVE-B BINARY-LONG.
          05 RM-CHAMBER-COUNT BINARY-LONG UNSIGNED.
       01 RM-LOCAL-FACTORS.
          05 RM-LOCAL-PHASE COMP-2.
          05 RM-LOCAL-A.
             10 RM-LOCAL-A-V COMP-2 OCCURS 8.
          05 RM-LOCAL-B.
             10 RM-LOCAL-B-V COMP-2 OCCURS 8.
       01 RM-KAK-DECOMPOSITION.
          05 RM-KAK-PHASE COMP-2.
          05 RM-KAK-A0.
             10 RM-KAK-A0-V COMP-2 OCCURS 8.
          05 RM-KAK-A1.
             10 RM-KAK-A1-V COMP-2 OCCURS 8.
          05 RM-KAK-C COMP-2 OCCURS 3.
          05 RM-KAK-B0.
             10 RM-KAK-B0-V COMP-2 OCCURS 8.
          05 RM-KAK-B1.
             10 RM-KAK-B1-V COMP-2 OCCURS 8.
