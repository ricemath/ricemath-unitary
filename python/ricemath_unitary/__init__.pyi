"""Typed public ctypes gate API."""

from collections.abc import Sequence
from dataclasses import dataclass
from enum import IntEnum
from typing import TypeAlias

Mat2: TypeAlias = tuple[tuple[complex, complex], tuple[complex, complex]]
Mat4: TypeAlias = tuple[tuple[complex, ...], ...]
Matrix: TypeAlias = Sequence[Sequence[complex | float | int]]
__version__: str

class LibraryNotFoundError(OSError): ...

class UnitaryError(Exception):
    code: int
    status: int
    status_name: str
    position: int | None
    name: str
    reason: str

class InvalidInputError(UnitaryError, ValueError): ...
class NoValueError(UnitaryError, ArithmeticError): ...

class MoveKind(IntEnum):
    NONE = 0
    SHIFT = 1
    SWAP = 2
    FLIP = 3

@dataclass(frozen=True)
class EulerAngles:
    theta: float
    phi: float
    lambda_: float
    phase: float

@dataclass(frozen=True)
class SymmetricEigen:
    phases: tuple[float, ...]
    o: tuple[tuple[float, ...], ...]

@dataclass(frozen=True)
class ChamberMove:
    kind: MoveKind
    a: int
    b: int

@dataclass(frozen=True)
class ChamberReduction:
    theta: tuple[float, ...]
    raw: tuple[float, ...]
    c: tuple[float, ...]
    moves: tuple[ChamberMove, ...]
    count: int

@dataclass(frozen=True)
class LocalFactors:
    phase: float
    a: Mat2
    b: Mat2

@dataclass(frozen=True)
class KakDecomposition:
    phase: float
    a0: Mat2
    a1: Mat2
    c: tuple[float, ...]
    b0: Mat2
    b1: Mat2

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
