// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_unitary.h.
import CRiceMathUnitary

/// The kind of an error of the library.
public enum UnitaryErrorKind: Int, Sendable, Equatable, CaseIterable {
    case invalidInput = 1
    case noValue
    case nullPointer
    case panic
    case unknownError
}

/// An error of the library, with the parts of the C error detail.
public struct UnitaryError: Error, Sendable, Equatable, CustomStringConvertible {
    public let kind: UnitaryErrorKind
    public let argumentIndex: Int
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    /// Makes an error of the package, for a fault that it finds before the call.
    public init(kind: UnitaryErrorKind, field: String, reason: String) {
        self.kind = kind
        argumentIndex = -1
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    init(status: Int32, detail: rm_unitary_error_detail) {
        let code = rm_unitary_error_kind(status)
        kind = UnitaryErrorKind(rawValue: Int(code)) ?? .unknownError
        argumentIndex = Int(status >> 8) - 1
        field = cString(detail.field)
        reason = cString(detail.reason)
        let set = detail.set
        expected = set & UInt32(RM_UNITARY_DETAIL_EXPECTED) != 0 ? detail.expected : nil
        found = set & UInt32(RM_UNITARY_DETAIL_FOUND) != 0 ? detail.found : nil
        index = set & UInt32(RM_UNITARY_DETAIL_INDEX) != 0 ? detail.index : nil
        expectedValue = set & UInt32(RM_UNITARY_DETAIL_EXPECTED_VALUE) != 0
            ? detail.expected_value : nil
        foundValue = set & UInt32(RM_UNITARY_DETAIL_FOUND_VALUE) != 0
            ? detail.found_value : nil
    }

    /// The name of the kind, as the C library writes it.
    public var kindName: String {
        String(cString: rm_unitary_error_kind_name(Int32(kind.rawValue)))
    }

    public var description: String {
        "\(kind) \(field): \(reason)"
    }
}

/// One move of a Weyl chamber reduction.
public struct ChamberMove: Sendable, Equatable {
    public let kind: Int
    public let a: Int
    public let b: Int
}

/// A complex number in double precision.
public struct Complex: Sendable, Equatable {
    public let re: Double
    public let im: Double
    init(raw r: [Double]) {
        re = r[0]
        im = r[1]
    }
    public var flat: [Double] { [re, im] }
}

/// A complex number in single precision.
public struct ComplexF: Sendable, Equatable {
    public let re: Float
    public let im: Float
    init(raw r: [Float]) {
        re = r[0]
        im = r[1]
    }
    public var flat: [Double] { [Double(re), Double(im)] }
}

/// A 2 by 2 complex matrix in double precision. Row by row, real part then imaginary part.
public struct Mat2: Sendable, Equatable {
    public let data: [Double]

    /// Makes a matrix from 8 numbers.
    public init(data: [Double]) throws {
        guard data.count == 8 else {
            let reason = "must hold 8 numbers"
            throw UnitaryError(kind: .invalidInput, field: "data", reason: reason)
        }
        self.data = data
    }

    init(raw: [Double]) {
        data = raw
    }

    /// The real part of one entry.
    public func re(_ row: Int, _ column: Int) -> Double { data[2 * (2 * row + column)] }

    /// The imaginary part of one entry.
    public func im(_ row: Int, _ column: Int) -> Double { data[2 * (2 * row + column) + 1] }

    public var flat: [Double] { data.map { Double($0) } }
}

/// A 2 by 2 complex matrix in single precision. Row by row, real part then imaginary part.
public struct Mat2F: Sendable, Equatable {
    public let data: [Float]

    /// Makes a matrix from 8 numbers.
    public init(data: [Float]) throws {
        guard data.count == 8 else {
            let reason = "must hold 8 numbers"
            throw UnitaryError(kind: .invalidInput, field: "data", reason: reason)
        }
        self.data = data
    }

    init(raw: [Float]) {
        data = raw
    }

    /// The real part of one entry.
    public func re(_ row: Int, _ column: Int) -> Float { data[2 * (2 * row + column)] }

    /// The imaginary part of one entry.
    public func im(_ row: Int, _ column: Int) -> Float { data[2 * (2 * row + column) + 1] }

    public var flat: [Double] { data.map { Double($0) } }
}

/// A 4 by 4 complex matrix in double precision. Row by row, real part then imaginary part.
public struct Mat4: Sendable, Equatable {
    public let data: [Double]

    /// Makes a matrix from 32 numbers.
    public init(data: [Double]) throws {
        guard data.count == 32 else {
            let reason = "must hold 32 numbers"
            throw UnitaryError(kind: .invalidInput, field: "data", reason: reason)
        }
        self.data = data
    }

    init(raw: [Double]) {
        data = raw
    }

    /// The real part of one entry.
    public func re(_ row: Int, _ column: Int) -> Double { data[2 * (4 * row + column)] }

    /// The imaginary part of one entry.
    public func im(_ row: Int, _ column: Int) -> Double { data[2 * (4 * row + column) + 1] }

    public var flat: [Double] { data.map { Double($0) } }
}

/// A 4 by 4 complex matrix in single precision. Row by row, real part then imaginary part.
public struct Mat4F: Sendable, Equatable {
    public let data: [Float]

    /// Makes a matrix from 32 numbers.
    public init(data: [Float]) throws {
        guard data.count == 32 else {
            let reason = "must hold 32 numbers"
            throw UnitaryError(kind: .invalidInput, field: "data", reason: reason)
        }
        self.data = data
    }

    init(raw: [Float]) {
        data = raw
    }

    /// The real part of one entry.
    public func re(_ row: Int, _ column: Int) -> Float { data[2 * (4 * row + column)] }

    /// The imaginary part of one entry.
    public func im(_ row: Int, _ column: Int) -> Float { data[2 * (4 * row + column) + 1] }

    public var flat: [Double] { data.map { Double($0) } }
}

/// The result type EulerAngles.
public struct EulerAngles: Sendable, Equatable {
    public let theta: Double
    public let phi: Double
    public let lambda: Double
    public let phase: Double
    init(raw r: [Double]) {
        theta = r[0]
        phi = r[1]
        lambda = r[2]
        phase = r[3]
    }
    public var flat: [Double] { [Double(theta)] + [Double(phi)] + [Double(lambda)] + [Double(phase)] }
}

/// The result type EulerAnglesF.
public struct EulerAnglesF: Sendable, Equatable {
    public let theta: Float
    public let phi: Float
    public let lambda: Float
    public let phase: Float
    init(raw r: [Float]) {
        theta = r[0]
        phi = r[1]
        lambda = r[2]
        phase = r[3]
    }
    public var flat: [Double] { [Double(theta)] + [Double(phi)] + [Double(lambda)] + [Double(phase)] }
}

/// The result type SymmetricEigen.
public struct SymmetricEigen: Sendable, Equatable {
    public let phases: [Double]
    public let o: [Double]
    init(raw r: [Double]) {
        phases = Array(r[0..<4])
        o = Array(r[4..<20])
    }
    public var flat: [Double] { phases.map { Double($0) } + o.map { Double($0) } }
}

/// The result type SymmetricEigenF.
public struct SymmetricEigenF: Sendable, Equatable {
    public let phases: [Float]
    public let o: [Float]
    init(raw r: [Float]) {
        phases = Array(r[0..<4])
        o = Array(r[4..<20])
    }
    public var flat: [Double] { phases.map { Double($0) } + o.map { Double($0) } }
}

/// The result type ChamberReduction.
public struct ChamberReduction: Sendable, Equatable {
    public let theta: [Double]
    public let raw: [Double]
    public let c: [Double]
    public let moves: [ChamberMove]
    init(raw r: [Double], moves m: [ChamberMove]) {
        theta = Array(r[0..<4])
        raw = Array(r[4..<7])
        c = Array(r[7..<10])
        moves = m
    }
    public var flat: [Double] { theta.map { Double($0) } + raw.map { Double($0) } + c.map { Double($0) } }
}

/// The result type ChamberReductionF.
public struct ChamberReductionF: Sendable, Equatable {
    public let theta: [Float]
    public let raw: [Float]
    public let c: [Float]
    public let moves: [ChamberMove]
    init(raw r: [Float], moves m: [ChamberMove]) {
        theta = Array(r[0..<4])
        raw = Array(r[4..<7])
        c = Array(r[7..<10])
        moves = m
    }
    public var flat: [Double] { theta.map { Double($0) } + raw.map { Double($0) } + c.map { Double($0) } }
}

/// The result type LocalFactors.
public struct LocalFactors: Sendable, Equatable {
    public let phase: Double
    public let a: Mat2
    public let b: Mat2
    init(raw r: [Double]) {
        phase = r[0]
        a = Mat2(raw: Array(r[1..<9]))
        b = Mat2(raw: Array(r[9..<17]))
    }
    public var flat: [Double] { [Double(phase)] + a.flat + b.flat }
}

/// The result type LocalFactorsF.
public struct LocalFactorsF: Sendable, Equatable {
    public let phase: Float
    public let a: Mat2F
    public let b: Mat2F
    init(raw r: [Float]) {
        phase = r[0]
        a = Mat2F(raw: Array(r[1..<9]))
        b = Mat2F(raw: Array(r[9..<17]))
    }
    public var flat: [Double] { [Double(phase)] + a.flat + b.flat }
}

/// The result type KakDecomposition.
public struct KakDecomposition: Sendable, Equatable {
    public let phase: Double
    public let a0: Mat2
    public let a1: Mat2
    public let c: [Double]
    public let b0: Mat2
    public let b1: Mat2
    init(raw r: [Double]) {
        phase = r[0]
        a0 = Mat2(raw: Array(r[1..<9]))
        a1 = Mat2(raw: Array(r[9..<17]))
        c = Array(r[17..<20])
        b0 = Mat2(raw: Array(r[20..<28]))
        b1 = Mat2(raw: Array(r[28..<36]))
    }
    public var flat: [Double] { [Double(phase)] + a0.flat + a1.flat + c.map { Double($0) } + b0.flat + b1.flat }
}

/// The result type KakDecompositionF.
public struct KakDecompositionF: Sendable, Equatable {
    public let phase: Float
    public let a0: Mat2F
    public let a1: Mat2F
    public let c: [Float]
    public let b0: Mat2F
    public let b1: Mat2F
    init(raw r: [Float]) {
        phase = r[0]
        a0 = Mat2F(raw: Array(r[1..<9]))
        a1 = Mat2F(raw: Array(r[9..<17]))
        c = Array(r[17..<20])
        b0 = Mat2F(raw: Array(r[20..<28]))
        b1 = Mat2F(raw: Array(r[28..<36]))
    }
    public var flat: [Double] { [Double(phase)] + a0.flat + a1.flat + c.map { Double($0) } + b0.flat + b1.flat }
}

/// The result type SpecialUnitary.
public struct SpecialUnitary: Sendable, Equatable {
    public let x: Mat4
    public let g: Double
    init(raw r: [Double]) {
        x = Mat4(raw: Array(r[0..<32]))
        g = r[32]
    }
    public var flat: [Double] { x.flat + [Double(g)] }
}

/// The result type SpecialUnitaryF.
public struct SpecialUnitaryF: Sendable, Equatable {
    public let x: Mat4F
    public let g: Float
    init(raw r: [Float]) {
        x = Mat4F(raw: Array(r[0..<32]))
        g = r[32]
    }
    public var flat: [Double] { x.flat + [Double(g)] }
}
