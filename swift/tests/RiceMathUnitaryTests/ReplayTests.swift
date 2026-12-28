import Foundation
import RiceMathUnitary
import XCTest

/// Replays the value tables of the repository, with the bound of the Java tests.
final class ReplayTests: XCTestCase {
    func numbers(_ s: Substring) -> [Double] {
        if s == "-" { return [] }
        return s.split(separator: ";").map {
            switch $0 {
            case "nan": return Double.nan
            case "inf": return Double.infinity
            case "-inf": return -Double.infinity
            default: return Double($0) ?? Double.nan
            }
        }
    }

    func observe(_ name: String, _ raw: [Double]) -> [Double] {
        switch name {
        case "symmetric_unitary_eigen": return Array(raw[0..<4])
        case "weyl_chamber": return Array(raw[7..<10])
        case "kak_decompose": return Array(raw[17..<20])
        case "kron_factor":
            return [1, 3, 9, 11].map { hypot(raw[$0], raw[$0 + 1]) }
        default: return raw
        }
    }

    func replay(_ file: String, table: [String: Replay], eps: Double) throws -> (Int, Set<String>) {
        let text = try RepoFiles.read(file)
        var rows = 0
        var seen = Set<String>()
        for line in text.split(separator: "\n") where !line.hasPrefix("#") && !line.hasPrefix("function\t") {
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertGreaterThanOrEqual(c.count, 9, "short row in \(file)")
            let name = String(c[0])
            let label = "\(file) \(name) \(c[2])"
            let run = try XCTUnwrap(table[name], "no Swift replay function for \(name)")
            seen.insert(name)
            if c[5] != "-" {
                XCTAssertThrowsError(try run(numbers(c[3]), numbers(c[4])), label) { error in
                    let want = c[5].split(separator: ":")
                    let kind: UnitaryErrorKind = want[0] == "NoValue" ? .noValue : .invalidInput
                    XCTAssertEqual((error as? UnitaryError)?.kind, kind, label)
                    if want.count > 1 {
                        XCTAssertEqual((error as? UnitaryError)?.field, String(want[1]), label)
                    }
                }
            } else {
                let got = observe(name, try run(numbers(c[3]), numbers(c[4])))
                let want = numbers(c[6])
                let bound = (Double(c[8]) ?? 0) * eps * (Double(c[7]) ?? 0)
                XCTAssertEqual(got.count, want.count, "shape of \(label)")
                for (i, w) in want.enumerated() where i < got.count {
                    XCTAssertLessThanOrEqual(abs(got[i] - w), bound, "value \(i) of \(label)")
                }
            }
            rows += 1
        }
        return (rows, seen)
    }

    func testValueTablesAgree() throws {
        let one = try replay("tests/fixtures/values.tsv", table: replayDouble, eps: Double.ulpOfOne)
        let two = try replay(
            "tests/fixtures/values_f32.tsv", table: replayFloat, eps: Double(Float.ulpOfOne))
        XCTAssertGreaterThan(one.0, 0)
        XCTAssertGreaterThan(two.0, 0)
        XCTAssertEqual(one.1.count, 26, "functions replayed in double")
        XCTAssertEqual(two.1.count, 26, "functions replayed in float")
        let reason = "no row in tests/fixtures/values.tsv, so there is no replay data"
        let none = wrappedFunctions.filter { !one.1.contains($0) }
        print("ReplayTests: \(one.0 + two.0) rows agree")
        for name in none { print("ReplayTests: no replay data for \(name): \(reason)") }
    }
}
