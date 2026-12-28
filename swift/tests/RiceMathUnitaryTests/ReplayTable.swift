// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_unitary.h.
import RiceMathUnitary

struct ReplayError: Error, CustomStringConvertible {
    let description: String
}

typealias Replay = @Sendable ([Double], [Double]) throws -> [Double]

struct ArgReader {
    let a: [Double]
    let ints: [Double]
    let count: Int
    var at = 0

    init(a: [Double], ints: [Double], count: Int) {
        self.a = a
        self.ints = ints
        self.count = count
    }

    mutating func take(_ n: Int) throws -> [Double] {
        guard at + n <= a.count else { throw ReplayError(description: "too few numbers") }
        defer { at += n }
        return Array(a[at..<at + n])
    }

    mutating func scalar() throws -> Double { try take(1)[0] }
    mutating func scalarF() throws -> Float { Float(try scalar()) }
    func dim() -> Int { Int(ints[0]) }
    mutating func mat2() throws -> Mat2 { try Mat2(data: take(8)) }
    mutating func mat2F() throws -> Mat2F { try Mat2F(data: take(8).map { Float($0) }) }
    mutating func mat4() throws -> Mat4 { try Mat4(data: take(32)) }
    mutating func mat4F() throws -> Mat4F { try Mat4F(data: take(32).map { Float($0) }) }
    mutating func rest() throws -> [Double] { try take(a.count - at) }
    mutating func restF() throws -> [Float] { try rest().map { Float($0) } }

    mutating func slice(_ i: Int) throws -> [Double] {
        if i == count - 1 { return try rest() }
        let full = 2 * dim() * dim()
        let ok = dim() >= 1 && dim() <= 16 && full <= a.count
        return try take(ok ? full : (a.count / 2) / 2 * 2)
    }

    mutating func sliceF(_ i: Int) throws -> [Float] { try slice(i).map { Float($0) } }

    func finish() throws {
        guard at == a.count else { throw ReplayError(description: "unused numbers") }
    }
}

let wrappedFunctions: [String] = ["rx", "ry", "rz", "u3", "canonical_gate", "kron", "zyz_angles", "u3_angles", "zxz_angles", "magic_basis", "from_magic_basis", "symmetric_unitary_eigen", "weyl_chamber", "weyl_coordinates", "makhlin_invariants", "makhlin_from_weyl", "kak_decompose", "kron_factor", "unitarity_defect", "trace_overlap", "process_fidelity", "average_gate_fidelity", "average_gate_infidelity", "frobenius_distance", "phase_invariant_distance", "special_unitary", "xyx_angles", "xzx_angles", "yzy_angles", "zsx_angles", "psx_angles", "rxx", "ryy", "rzz", "cphase", "fsim", "controlled", "entangling_power_from_weyl", "entangling_power", "locally_equivalent", "operator_schmidt_from_weyl", "operator_entanglement_from_weyl", "operator_entanglement", "diamond_distance_one_qubit", "canonical_overlap", "canonical_process_fidelity", "canonical_average_gate_infidelity", "three_cnot_angles", "three_cnot_circuit", "synthesize", "mirror_weyl_coordinates", "mirror_from_weyl", "cnot_count_from_weyl", "cnot_count", "is_perfect_entangler", "diamond_distance_from_phases"]

let replayDouble: [String: Replay] = [
    "rx": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try rx(a0)
        return value.flat
    },
    "ry": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try ry(a0)
        return value.flat
    },
    "rz": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try rz(a0)
        return value.flat
    },
    "u3": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.scalar()
        let a1 = try r.scalar()
        let a2 = try r.scalar()
        try r.finish()
        let value = try u3(a0, a1, a2)
        return value.flat
    },
    "canonical_gate": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.scalar()
        let a1 = try r.scalar()
        let a2 = try r.scalar()
        try r.finish()
        let value = try canonicalGate(a0, a1, a2)
        return value.flat
    },
    "kron": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat2()
        let a1 = try r.mat2()
        try r.finish()
        let value = try kron(a0, a1)
        return value.flat
    },
    "zyz_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try zyzAngles(a0)
        return value.flat
    },
    "u3_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try u3Angles(a0)
        return value.flat
    },
    "zxz_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try zxzAngles(a0)
        return value.flat
    },
    "magic_basis": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try magicBasis(a0)
        return value.flat
    },
    "from_magic_basis": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try fromMagicBasis(a0)
        return value.flat
    },
    "symmetric_unitary_eigen": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try symmetricUnitaryEigen(a0)
        return value.flat
    },
    "weyl_chamber": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try weylChamber(a0)
        return value.flat
    },
    "weyl_coordinates": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try weylCoordinates(a0)
        return value.map { Double($0) }
    },
    "makhlin_invariants": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try makhlinInvariants(a0)
        return value.map { Double($0) }
    },
    "makhlin_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try makhlinFromWeyl(a0)
        return value.map { Double($0) }
    },
    "kak_decompose": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try kakDecompose(a0)
        return value.flat
    },
    "kron_factor": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try kronFactor(a0)
        return value.flat
    },
    "unitarity_defect": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        try r.finish()
        let value = try unitarityDefect(a0, a1)
        return [Double(value)]
    },
    "trace_overlap": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try traceOverlap(a0, a1, a2)
        return value.flat
    },
    "process_fidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try processFidelity(a0, a1, a2)
        return [Double(value)]
    },
    "average_gate_fidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try averageGateFidelity(a0, a1, a2)
        return [Double(value)]
    },
    "average_gate_infidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try averageGateInfidelity(a0, a1, a2)
        return [Double(value)]
    },
    "frobenius_distance": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try frobeniusDistance(a0, a1, a2)
        return [Double(value)]
    },
    "phase_invariant_distance": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.slice(1)
        let a2 = try r.slice(2)
        try r.finish()
        let value = try phaseInvariantDistance(a0, a1, a2)
        return [Double(value)]
    },
    "special_unitary": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try specialUnitary(a0)
        return value.flat
    },
    "xyx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try xyxAngles(a0)
        return value.flat
    },
    "xzx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try xzxAngles(a0)
        return value.flat
    },
    "yzy_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try yzyAngles(a0)
        return value.flat
    },
    "zsx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try zsxAngles(a0)
        return value.map { Double($0) }
    },
    "psx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try psxAngles(a0)
        return value.map { Double($0) }
    },
    "rxx": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try rxx(a0)
        return value.flat
    },
    "ryy": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try ryy(a0)
        return value.flat
    },
    "rzz": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try rzz(a0)
        return value.flat
    },
    "cphase": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalar()
        try r.finish()
        let value = try cphase(a0)
        return value.flat
    },
    "fsim": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.scalar()
        let a1 = try r.scalar()
        try r.finish()
        let value = try fsim(a0, a1)
        return value.flat
    },
    "controlled": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2()
        try r.finish()
        let value = try controlled(a0)
        return value.flat
    },
    "entangling_power_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try entanglingPowerFromWeyl(a0)
        return [Double(value)]
    },
    "entangling_power": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try entanglingPower(a0)
        return [Double(value)]
    },
    "locally_equivalent": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.mat4()
        let a1 = try r.mat4()
        let a2 = try r.scalar()
        try r.finish()
        let value = try locallyEquivalent(a0, a1, a2)
        return [value ? 1 : 0]
    },
    "operator_schmidt_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try operatorSchmidtFromWeyl(a0)
        return value.map { Double($0) }
    },
    "operator_entanglement_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try operatorEntanglementFromWeyl(a0)
        return [Double(value)]
    },
    "operator_entanglement": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try operatorEntanglement(a0)
        return [Double(value)]
    },
    "diamond_distance_one_qubit": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat2()
        let a1 = try r.mat2()
        try r.finish()
        let value = try diamondDistanceOneQubit(a0, a1)
        return [Double(value)]
    },
    "three_cnot_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try threeCnotAngles(a0)
        return value.map { Double($0) }
    },
    "three_cnot_circuit": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try threeCnotCircuit(a0)
        return value.flat
    },
    "synthesize": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try synthesize(a0)
        return value.flat
    },
    "mirror_weyl_coordinates": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4()
        try r.finish()
        let value = try mirrorWeylCoordinates(a0)
        return value.map { Double($0) }
    },
    "mirror_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try mirrorFromWeyl(a0)
        return value.map { Double($0) }
    },
    "cnot_count": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat4()
        let a1 = try r.scalar()
        try r.finish()
        let value = try cnotCount(a0, a1)
        return [Double(value)]
    },
    "is_perfect_entangler": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try isPerfectEntangler(a0)
        return [value ? 1 : 0]
    },
    "diamond_distance_from_phases": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.rest()
        try r.finish()
        let value = try diamondDistanceFromPhases(a0)
        return [Double(value)]
    },
]

let replayFloat: [String: Replay] = [
    "rx": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try rx(a0)
        return value.flat
    },
    "ry": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try ry(a0)
        return value.flat
    },
    "rz": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try rz(a0)
        return value.flat
    },
    "u3": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.scalarF()
        let a1 = try r.scalarF()
        let a2 = try r.scalarF()
        try r.finish()
        let value = try u3(a0, a1, a2)
        return value.flat
    },
    "canonical_gate": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.scalarF()
        let a1 = try r.scalarF()
        let a2 = try r.scalarF()
        try r.finish()
        let value = try canonicalGate(a0, a1, a2)
        return value.flat
    },
    "kron": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat2F()
        let a1 = try r.mat2F()
        try r.finish()
        let value = try kron(a0, a1)
        return value.flat
    },
    "zyz_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try zyzAngles(a0)
        return value.flat
    },
    "u3_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try u3Angles(a0)
        return value.flat
    },
    "zxz_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try zxzAngles(a0)
        return value.flat
    },
    "magic_basis": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try magicBasis(a0)
        return value.flat
    },
    "from_magic_basis": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try fromMagicBasis(a0)
        return value.flat
    },
    "symmetric_unitary_eigen": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try symmetricUnitaryEigen(a0)
        return value.flat
    },
    "weyl_chamber": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try weylChamber(a0)
        return value.flat
    },
    "weyl_coordinates": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try weylCoordinates(a0)
        return value.map { Double($0) }
    },
    "makhlin_invariants": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try makhlinInvariants(a0)
        return value.map { Double($0) }
    },
    "makhlin_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try makhlinFromWeyl(a0)
        return value.map { Double($0) }
    },
    "kak_decompose": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try kakDecompose(a0)
        return value.flat
    },
    "kron_factor": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try kronFactor(a0)
        return value.flat
    },
    "unitarity_defect": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        try r.finish()
        let value = try unitarityDefect(a0, a1)
        return [Double(value)]
    },
    "trace_overlap": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try traceOverlap(a0, a1, a2)
        return value.flat
    },
    "process_fidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try processFidelity(a0, a1, a2)
        return [Double(value)]
    },
    "average_gate_fidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try averageGateFidelity(a0, a1, a2)
        return [Double(value)]
    },
    "average_gate_infidelity": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try averageGateInfidelity(a0, a1, a2)
        return [Double(value)]
    },
    "frobenius_distance": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try frobeniusDistance(a0, a1, a2)
        return [Double(value)]
    },
    "phase_invariant_distance": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = r.dim()
        let a1 = try r.sliceF(1)
        let a2 = try r.sliceF(2)
        try r.finish()
        let value = try phaseInvariantDistance(a0, a1, a2)
        return [Double(value)]
    },
    "special_unitary": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try specialUnitary(a0)
        return value.flat
    },
    "xyx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try xyxAngles(a0)
        return value.flat
    },
    "xzx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try xzxAngles(a0)
        return value.flat
    },
    "yzy_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try yzyAngles(a0)
        return value.flat
    },
    "zsx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try zsxAngles(a0)
        return value.map { Double($0) }
    },
    "psx_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try psxAngles(a0)
        return value.map { Double($0) }
    },
    "rxx": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try rxx(a0)
        return value.flat
    },
    "ryy": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try ryy(a0)
        return value.flat
    },
    "rzz": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try rzz(a0)
        return value.flat
    },
    "cphase": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.scalarF()
        try r.finish()
        let value = try cphase(a0)
        return value.flat
    },
    "fsim": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.scalarF()
        let a1 = try r.scalarF()
        try r.finish()
        let value = try fsim(a0, a1)
        return value.flat
    },
    "controlled": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat2F()
        try r.finish()
        let value = try controlled(a0)
        return value.flat
    },
    "entangling_power_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try entanglingPowerFromWeyl(a0)
        return [Double(value)]
    },
    "entangling_power": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try entanglingPower(a0)
        return [Double(value)]
    },
    "locally_equivalent": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 3)
        let a0 = try r.mat4F()
        let a1 = try r.mat4F()
        let a2 = try r.scalarF()
        try r.finish()
        let value = try locallyEquivalent(a0, a1, a2)
        return [value ? 1 : 0]
    },
    "operator_schmidt_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try operatorSchmidtFromWeyl(a0)
        return value.map { Double($0) }
    },
    "operator_entanglement_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try operatorEntanglementFromWeyl(a0)
        return [Double(value)]
    },
    "operator_entanglement": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try operatorEntanglement(a0)
        return [Double(value)]
    },
    "diamond_distance_one_qubit": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat2F()
        let a1 = try r.mat2F()
        try r.finish()
        let value = try diamondDistanceOneQubit(a0, a1)
        return [Double(value)]
    },
    "three_cnot_angles": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try threeCnotAngles(a0)
        return value.map { Double($0) }
    },
    "three_cnot_circuit": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try threeCnotCircuit(a0)
        return value.flat
    },
    "synthesize": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try synthesize(a0)
        return value.flat
    },
    "mirror_weyl_coordinates": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.mat4F()
        try r.finish()
        let value = try mirrorWeylCoordinates(a0)
        return value.map { Double($0) }
    },
    "mirror_from_weyl": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try mirrorFromWeyl(a0)
        return value.map { Double($0) }
    },
    "cnot_count": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 2)
        let a0 = try r.mat4F()
        let a1 = try r.scalarF()
        try r.finish()
        let value = try cnotCount(a0, a1)
        return [Double(value)]
    },
    "is_perfect_entangler": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try isPerfectEntangler(a0)
        return [value ? 1 : 0]
    },
    "diamond_distance_from_phases": { ints, a in
        var r = ArgReader(a: a, ints: ints, count: 1)
        let a0 = try r.restF()
        try r.finish()
        let value = try diamondDistanceFromPhases(a0)
        return [Double(value)]
    },
]
