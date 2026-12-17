      * Structs of the C library, single precision (COMP-1), for the _f32 functions.
      * Each 01 item has the byte layout of the C struct of the same name.
       01 RM-COMPLEX-F32.
          05 RM-COMPLEX-F32-RE COMP-1.
          05 RM-COMPLEX-F32-IM COMP-1.
       01 RM-MAT2-F32.
          05 RM-MAT2-F32-ROW OCCURS 2.
             10 RM-MAT2-F32-M OCCURS 2.
                15 RM-MAT2-F32-RE COMP-1.
                15 RM-MAT2-F32-IM COMP-1.
       01 RM-MAT4-F32.
          05 RM-MAT4-F32-ROW OCCURS 4.
             10 RM-MAT4-F32-M OCCURS 4.
                15 RM-MAT4-F32-RE COMP-1.
                15 RM-MAT4-F32-IM COMP-1.
       01 RM-EULER-ANGLES-F32.
          05 RM-EULER-F32-THETA COMP-1.
          05 RM-EULER-F32-PHI COMP-1.
          05 RM-EULER-F32-LAMBDA COMP-1.
          05 RM-EULER-F32-PHASE COMP-1.
       01 RM-SYMMETRIC-EIGEN-F32.
          05 RM-EIGEN-F32-PHASES COMP-1 OCCURS 4.
          05 RM-EIGEN-F32-O-ROW OCCURS 4.
             10 RM-EIGEN-F32-O COMP-1 OCCURS 4.
       01 RM-CHAMBER-REDUCTION-F32.
          05 RM-CHAMBER-F32-THETA COMP-1 OCCURS 4.
          05 RM-CHAMBER-F32-RAW COMP-1 OCCURS 3.
          05 RM-CHAMBER-F32-C COMP-1 OCCURS 3.
          05 RM-CHAMBER-F32-MOVES OCCURS 10.
             10 RM-CHAMBER-F32-MOVE-KIND BINARY-LONG.
             10 RM-CHAMBER-F32-MOVE-A BINARY-LONG.
             10 RM-CHAMBER-F32-MOVE-B BINARY-LONG.
          05 RM-CHAMBER-F32-COUNT BINARY-LONG UNSIGNED.
       01 RM-LOCAL-FACTORS-F32.
          05 RM-LOCAL-F32-PHASE COMP-1.
          05 RM-LOCAL-F32-A.
             10 RM-LOCAL-F32-A-V COMP-1 OCCURS 8.
          05 RM-LOCAL-F32-B.
             10 RM-LOCAL-F32-B-V COMP-1 OCCURS 8.
       01 RM-KAK-DECOMPOSITION-F32.
          05 RM-KAK-F32-PHASE COMP-1.
          05 RM-KAK-F32-A0.
             10 RM-KAK-F32-A0-V COMP-1 OCCURS 8.
          05 RM-KAK-F32-A1.
             10 RM-KAK-F32-A1-V COMP-1 OCCURS 8.
          05 RM-KAK-F32-C COMP-1 OCCURS 3.
          05 RM-KAK-F32-B0.
             10 RM-KAK-F32-B0-V COMP-1 OCCURS 8.
          05 RM-KAK-F32-B1.
             10 RM-KAK-F32-B1-V COMP-1 OCCURS 8.
