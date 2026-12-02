# Copyright 2026 Kevin J. Rice

from collections.abc import Sequence
from typing import TypeAlias

from ._functions import (
    ChamberMove as ChamberMove,
)
from ._functions import (
    ChamberReduction as ChamberReduction,
)
from ._functions import (
    EulerAngles as EulerAngles,
)
from ._functions import (
    KakDecomposition as KakDecomposition,
)
from ._functions import (
    LocalFactors as LocalFactors,
)
from ._functions import (
    Mat2 as Mat2,
)
from ._functions import (
    Mat4 as Mat4,
)
from ._functions import (
    MoveKind as MoveKind,
)
from ._functions import (
    SymmetricEigen as SymmetricEigen,
)
from ._native import (
    InvalidInputError as InvalidInputError,
)
from ._native import (
    LibraryNotFoundError as LibraryNotFoundError,
)
from ._native import (
    NoValueError as NoValueError,
)
from ._native import (
    UnitaryError as UnitaryError,
)

Matrix: TypeAlias = Sequence[Sequence[complex | float | int]]
__version__: str

def rx(theta: float) -> Mat2: ...
def rx_f32(theta: float) -> Mat2: ...
def ry(theta: float) -> Mat2: ...
def ry_f32(theta: float) -> Mat2: ...
def rz(theta: float) -> Mat2: ...
def rz_f32(theta: float) -> Mat2: ...
def u3(theta: float, phi: float, lambda_: float) -> Mat2: ...
def u3_f32(theta: float, phi: float, lambda_: float) -> Mat2: ...
def canonical_gate(a: float, b: float, c: float) -> Mat4: ...
def canonical_gate_f32(a: float, b: float, c: float) -> Mat4: ...
def kron(a: Matrix, b: Matrix) -> Mat4: ...
def kron_f32(a: Matrix, b: Matrix) -> Mat4: ...
def zyz_angles(u: Matrix) -> EulerAngles: ...
def zyz_angles_f32(u: Matrix) -> EulerAngles: ...
def u3_angles(u: Matrix) -> EulerAngles: ...
def u3_angles_f32(u: Matrix) -> EulerAngles: ...
def zxz_angles(u: Matrix) -> EulerAngles: ...
def zxz_angles_f32(u: Matrix) -> EulerAngles: ...
