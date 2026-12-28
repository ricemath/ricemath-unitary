import Foundation

/// Finds files of the repository from the place of this source file.
enum RepoFiles {
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()

    static func read(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }

    static func swiftSources(in folder: String) throws -> String {
        let url = root.appendingPathComponent(folder)
        let names = try FileManager.default.contentsOfDirectory(atPath: url.path)
        return try names.filter { $0.hasSuffix(".swift") }.sorted().map {
            try String(contentsOf: url.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }
}
