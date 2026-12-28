import XCTest

/// Every function of the C headers has a call in the wrapper or a reason in the table.
final class CoverageTests: XCTestCase {
    func names(_ header: String) -> [String] {
        let pattern = #"^[\w \*]+?\*?(rm_unitary_\w+)\("#
        let regex = try? NSRegularExpression(pattern: pattern, options: [.anchorsMatchLines])
        let range = NSRange(header.startIndex..., in: header)
        return (regex?.matches(in: header, range: range) ?? []).compactMap {
            Range($0.range(at: 1), in: header).map { String(header[$0]) }
        }
    }

    func excluded() throws -> Set<String> {
        let table = try RepoFiles.read("swift/not-in-this-package.tsv")
        var found = Set<String>()
        for line in table.split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv needs a reason: \(line)")
            XCTAssertFalse(cells.last?.isEmpty ?? true, "no reason for \(line)")
            if let first = cells.first { found.insert(String(first)) }
        }
        return found
    }

    func testEveryHeaderFunctionIsWrappedOrExplained() throws {
        let header = try RepoFiles.read("capi/include/ricemath_unitary.h")
        let all = names(header)
        XCTAssertFalse(all.isEmpty, "no function name was found in the C headers")
        let wrapper = try RepoFiles.swiftSources(in: "swift/Sources/RiceMathUnitary")
        let reasons = try excluded()
        var missing: [String] = []
        for name in all where !wrapper.contains("\(name)(") && !reasons.contains(name) {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing)")
    }

    func testEveryWrappedFunctionIsOnThePage() throws {
        let page = try RepoFiles.read("swift/README.md")
        for name in wrappedFunctions {
            let parts = name.split(separator: "_").map(String.init)
            let swiftName = parts[0] + parts.dropFirst().map { $0.capitalized }.joined()
            XCTAssertTrue(page.contains("| `\(swiftName)` |"), "no line on the page for \(swiftName)")
        }
    }
}
