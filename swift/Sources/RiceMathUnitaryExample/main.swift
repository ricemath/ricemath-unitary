import Foundation
import RiceMathUnitary

func show(_ x: Double) -> String {
    String(format: "%.6f", x + 0.0)
}

do {
    let gate = try canonicalGate(Double.pi / 4, 0.0, 0.0)
    let weyl = try weylCoordinates(gate)
    print("Weyl coordinates: \(show(weyl[0])) \(show(weyl[1])) \(show(weyl[2]))")
    print("CNOT gates needed: \(try cnotCount(gate, 1e-9))")
    let defect = try unitarityDefect(2, try rx(Double.pi / 2).data)
    print("Defect of rx(pi/2): \(show(defect))")
    _ = try rx(Double.nan)
} catch let error as UnitaryError {
    print("Error kind: \(error.kind)")
    print("Field: \(error.field)")
    print("Reason: \(error.reason)")
}
