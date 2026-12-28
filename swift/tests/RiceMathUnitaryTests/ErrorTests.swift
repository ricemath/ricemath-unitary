import RiceMathUnitary
import XCTest

final class ErrorTests: XCTestCase {
    func testNotFiniteAngleThrowsInvalidInput() {
        XCTAssertThrowsError(try rx(Double.nan)) { error in
            guard let e = error as? UnitaryError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "theta")
            XCTAssertEqual(e.reason, "must be finite")
            XCTAssertEqual(e.kindName, "invalid_input")
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try rx(Float.infinity)) { error in
            XCTAssertEqual((error as? UnitaryError)?.kind, .invalidInput)
        }
    }

    func testWrongLengthThrowsBeforeTheCall() {
        XCTAssertThrowsError(try Mat2(data: [1, 2, 3])) { error in
            XCTAssertEqual((error as? UnitaryError)?.field, "data")
        }
        XCTAssertThrowsError(try weylChamber([1.0, 2.0])) { error in
            XCTAssertEqual((error as? UnitaryError)?.kind, .invalidInput)
        }
    }

    func testBadDimensionNamesTheArgument() {
        XCTAssertThrowsError(try unitarityDefect(0, [1.0, 0.0])) { error in
            guard let e = error as? UnitaryError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "d")
            XCTAssertEqual(e.argumentIndex, 0)
        }
    }

    func testGoodCallsDoNotThrow() throws {
        let m = try rx(0.5)
        XCTAssertEqual(m.re(0, 0), 0.5.cosHalf, accuracy: 1e-12)
        XCTAssertFalse(version().isEmpty)
    }
}

private extension Double {
    var cosHalf: Double { (self / 2).cosine }
    var cosine: Double {
        var term = 1.0
        var sum = 1.0
        for k in 1..<20 {
            term *= -self * self / Double((2 * k - 1) * (2 * k))
            sum += term
        }
        return sum
    }
}
