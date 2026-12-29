// swift-tools-version:6.0
// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The Swift packages. SwiftPM reads a package from the root of its repository only, so this file is here.
import PackageDescription

let package = Package(
    name: "codeupipe",
    platforms: [.macOS(.v13), .iOS(.v16), .tvOS(.v16), .watchOS(.v9)],
    products: [
        .library(name: "Codeupipe", targets: ["Codeupipe"]),
        .library(name: "CodeupipeSyntax", targets: ["CodeupipeSyntax"]),
        .executable(name: "codeupipe-lint", targets: ["codeupipe-lint"]),
    ],
    targets: [
        .target(name: "Codeupipe", path: "packages/codeupipe-swift/Sources/Codeupipe"),
        .target(name: "Pricing", dependencies: ["Codeupipe"], path: "packages/codeupipe-swift/Examples/Pricing"),
        .executableTarget(
            name: "pricing-example", dependencies: ["Codeupipe", "Pricing"],
            path: "packages/codeupipe-swift/Examples/PricingMain"),
        .target(
            name: "PricingAsync", dependencies: ["Codeupipe", "Pricing"],
            path: "packages/codeupipe-swift/Examples/PricingAsync"),
        .executableTarget(
            name: "pricing-async-example", dependencies: ["Codeupipe", "PricingAsync"],
            path: "packages/codeupipe-swift/Examples/PricingAsyncMain"),
        .target(
            name: "CodeupipeSyntax", dependencies: ["Codeupipe"],
            path: "packages/codeupipe-syntax-swift/Sources/CodeupipeSyntax"),
        .target(
            name: "CodeupipeLint", dependencies: ["Codeupipe", "CodeupipeSyntax"],
            path: "packages/codeupipe-lint-swift/Sources/CodeupipeLint"),
        .executableTarget(
            name: "codeupipe-lint", dependencies: ["CodeupipeLint"], path: "packages/codeupipe-lint-swift/Sources/Main"),
        .testTarget(
            name: "CodeupipeLintTests", dependencies: ["CodeupipeLint"],
            path: "packages/codeupipe-lint-swift/Tests/CodeupipeLintTests"),
        .executableTarget(
            name: "cup-runner", dependencies: ["Codeupipe", "CodeupipeSyntax"], path: "conformance/runners/swift/Sources"),
        .testTarget(
            name: "CodeupipeSyntaxTests", dependencies: ["CodeupipeSyntax"],
            path: "packages/codeupipe-syntax-swift/Tests/CodeupipeSyntaxTests"),
        .testTarget(
            name: "CodeupipeTests", dependencies: ["Codeupipe", "Pricing", "PricingAsync"],
            path: "packages/codeupipe-swift/Tests/CodeupipeTests"),
    ]
)
