// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_unitary.h.
import CRiceMathUnitary

func cString<S>(_ tuple: S) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func readNumbers<S, T: BitwiseCopyable>(_ value: S, as _: T.Type, count: Int) -> [T] {
    withUnsafeBytes(of: value) { raw in
        (0..<count).map {
            raw.loadUnaligned(fromByteOffset: $0 * MemoryLayout<T>.stride, as: T.self)
        }
    }
}

func makeStruct<S, T: BitwiseCopyable>(_ blank: S, _ numbers: [T]) -> S {
    var value = blank
    withUnsafeMutableBytes(of: &value) { raw in
        for (i, x) in numbers.enumerated() {
            raw.storeBytes(of: x, toByteOffset: i * MemoryLayout<T>.stride, as: T.self)
        }
    }
    return value
}

func readMoves<S>(_ moves: S, count: Int) -> [ChamberMove] {
    withUnsafeBytes(of: moves) { raw in
        (0..<min(count, Int(RM_UNITARY_MAX_MOVES))).map { i in
            let at = i * MemoryLayout<rm_unitary_chamber_move>.stride
            return ChamberMove(
                kind: Int(raw.loadUnaligned(fromByteOffset: at, as: Int32.self)),
                a: Int(raw.loadUnaligned(fromByteOffset: at + 4, as: Int32.self)),
                b: Int(raw.loadUnaligned(fromByteOffset: at + 8, as: Int32.self)))
        }
    }
}

func check(_ status: Int32, _ detail: rm_unitary_error_detail) throws {
    if status != 0 {
        throw UnitaryError(status: status, detail: detail)
    }
}

func needCount<T>(_ values: [T], _ count: Int, _ field: String) throws {
    if values.count != count {
        let reason = "must hold \(count) numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
}

func pairs(_ values: [Double], _ field: String) throws -> [rm_unitary_complex] {
    if values.count % 2 != 0 {
        let reason = "must hold pairs of numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
    return stride(from: 0, to: values.count, by: 2).map {
        rm_unitary_complex(re: values[$0], im: values[$0 + 1])
    }
}

func pairsF(_ values: [Float], _ field: String) throws -> [rm_unitary_complex_f32] {
    if values.count % 2 != 0 {
        let reason = "must hold pairs of numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
    return stride(from: 0, to: values.count, by: 2).map {
        rm_unitary_complex_f32(re: values[$0], im: values[$0 + 1])
    }
}

/// Returns the version text of the C library.
public func version() -> String {
    String(cString: rm_unitary_version())
}
