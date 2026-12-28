// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathHelmholtz",
    products: [
        .library(name: "RiceMathHelmholtz", targets: ["RiceMathHelmholtz"]),
        .executable(name: "RiceMathHelmholtzExample", targets: ["RiceMathHelmholtzExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathHelmholtz", path: "Sources/CRiceMathHelmholtz"),
        .target(name: "RiceMathHelmholtz", dependencies: ["CRiceMathHelmholtz"]),
        .executableTarget(
            name: "RiceMathHelmholtzExample", dependencies: ["RiceMathHelmholtz"]),
        .testTarget(
            name: "RiceMathHelmholtzTests", dependencies: ["RiceMathHelmholtz"],
            path: "tests/RiceMathHelmholtzTests"),
    ],
    swiftLanguageModes: [.v6]
)
