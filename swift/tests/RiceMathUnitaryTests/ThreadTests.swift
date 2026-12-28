import RiceMathUnitary
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() async throws {
        let gate = try canonicalGate(0.7, 0.3, 0.1)
        let expected = try weylCoordinates(gate)
        let results = await withTaskGroup(of: [Double].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var last: [Double] = []
                    for _ in 0..<200 {
                        last = (try? weylCoordinates(gate)) ?? []
                    }
                    return last
                }
            }
            var all: [[Double]] = []
            for await r in group { all.append(r) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for r in results { XCTAssertEqual(r, expected) }
    }
}
