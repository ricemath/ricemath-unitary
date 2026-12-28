// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathUnitary",
    products: [
        .library(name: "RiceMathUnitary", targets: ["RiceMathUnitary"]),
        .executable(name: "RiceMathUnitaryExample", targets: ["RiceMathUnitaryExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathUnitary", path: "Sources/CRiceMathUnitary"),
        .target(name: "RiceMathUnitary", dependencies: ["CRiceMathUnitary"]),
        .executableTarget(name: "RiceMathUnitaryExample", dependencies: ["RiceMathUnitary"]),
        .testTarget(
            name: "RiceMathUnitaryTests",
            dependencies: ["RiceMathUnitary"],
            path: "tests/RiceMathUnitaryTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
