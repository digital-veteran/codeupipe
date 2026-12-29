// swift-tools-version:6.0
// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// A package of its own, so that a project that uses codeupipe does not download the YAML reader.
import PackageDescription

let package = Package(
    name: "codeupipe-add",
    platforms: [.macOS(.v13)],
    products: [.executable(name: "cup-add", targets: ["cup-add"])],
    dependencies: [
        .package(name: "codeupipe", path: "../.."),
        .package(url: "https://github.com/jpsim/Yams", from: "6.0.0"),
    ],
    targets: [
        .target(
            name: "CupAdd",
            dependencies: [
                .product(name: "Codeupipe", package: "codeupipe"), .product(name: "CodeupipeSyntax", package: "codeupipe"),
                "Yams",
            ]),
        .executableTarget(name: "cup-add", dependencies: ["CupAdd"], path: "Sources/Main"),
        .testTarget(name: "CupAddTests", dependencies: ["CupAdd"]),
    ]
)
