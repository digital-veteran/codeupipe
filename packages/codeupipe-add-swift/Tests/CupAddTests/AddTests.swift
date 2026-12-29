// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Foundation
import XCTest

@testable import CupAdd

/// The parts that the cases of conformance/add/cases.json do not judge.
final class AddTests: XCTestCase {
    private var folder = ""

    override func setUpWithError() throws {
        folder = NSTemporaryDirectory() + "cup-add-" + UUID().uuidString
        try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
        try write(
            "Package.swift",
            """
            // .target(name: "No")
            let package = Package(name: "shop", products: [.library(name: "Shop", targets: ["Shop"])], targets: [
                .target(name: "Shop", dependencies: [.target(name: "Parts"), "Codeupipe"]),
                .executableTarget(name: "App", path: "app"), .target(name: "Rates", path: "app/rates/"),
                .testTarget(name: "RatesTests", dependencies: ["Rates"], path: "checks"),
            ])
            """)
    }

    override func tearDownWithError() throws { try FileManager.default.removeItem(atPath: folder) }

    private func write(_ path: String, _ text: String) throws {
        try text.write(toFile: folder + "/" + path, atomically: true, encoding: .utf8)
    }

    private func read(_ path: String) throws -> String { try String(contentsOfFile: folder + "/" + path, encoding: .utf8) }

    private func add(_ args: String...) throws -> [String] {
        try AddPipeline().run(AddRun(root: folder, args: args)).written
    }

    private func layout(_ text: String) throws -> [String] {
        try write("l.yaml", text)
        return try LayoutPipeline().run(AddRun(root: folder, args: ["--layout=l.yaml"])).written
    }

    private func refusal(_ work: () throws -> [String]) -> String {
        do { return "it was not refused: \(try work())" } catch { return (error as? Refusal)?.message ?? "\(error)" }
    }

    func testTheModuleAndThePlaceOfTheTestComeFromTheManifest() throws {
        XCTAssertEqual(try add("hook", "A"), ["Sources/Shop/AHook.swift", "Tests/ShopTests/AHookTests.swift"])
        XCTAssertEqual(
            try add("filter", "A", "./Sources//Shop/x/../Pricing/"),
            ["Sources/Shop/Pricing/AFilter.swift", "Tests/ShopTests/Pricing/AFilterTests.swift"])
        XCTAssertTrue(
            try read("Tests/ShopTests/Pricing/AFilterTests.swift").contains("\nimport XCTest\n\n@testable import Shop\n"))
        XCTAssertEqual(try add("tap", "A", "app/rates/in"), ["app/rates/in/ATap.swift", "checks/in/ATapTests.swift"])
        XCTAssertEqual(try add("tap", "B", "app"), ["app/BTap.swift", "Tests/AppTests/BTapTests.swift"])
        XCTAssertEqual(
            try add("tap", "A", "Sources/Other/x"), ["Sources/Other/x/ATap.swift", "Tests/OtherTests/x/ATapTests.swift"])
        XCTAssertEqual(try add("tap", "A", "."), ["ATap.swift", "Tests/ShopTests/ATapTests.swift"])
        try FileManager.default.removeItem(atPath: folder + "/Package.swift")
        XCTAssertTrue(refusal { try add("tap", "C") }.contains("give the directory"))
    }

    func testADescriptionStaysInTheComment() throws {
        _ = try add("filter", "A", "--description=one\r\n\ntwo */")
        XCTAssertTrue(try read("Sources/Shop/AFilter.swift").hasPrefix("// AFilter: one\n//\n// two */\nimport Codeupipe\n"))
    }

    func testAnArgumentThatCannotBeUsedIsRefused() throws {
        XCTAssertTrue(refusal { try add("filter", "A", "--description") }.contains("needs a text"))
        XCTAssertTrue(refusal { try add("filter", "A", "b", "c") }.contains("Too many arguments"))
        XCTAssertTrue(refusal { try add("filter", "A", "--desc", "x") }.contains("Unknown option --desc"))
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: folder), ["Package.swift"])
    }

    func testAScalarOfYamlHasItsType() throws {
        XCTAssertTrue(
            refusal { try layout("lang: swift\ncomponents: [{kind: filter, name: 12}]\n") }.contains("has no name"))
        XCTAssertTrue(refusal { try layout("lang: [swift") }.contains("cannot be read"))
        XCTAssertEqual(
            refusal { try layout("lang: swift\nlang: go\n") },
            "The layout l.yaml, line 2 has the key lang two times in one mapping. Keep one.")
        XCTAssertEqual(
            try layout("lang: \"swift\"\ncomponents: [{kind: tap, name: 'true'}]\n").first, "Sources/Shop/TrueTap.swift")
    }

    func testTheStepsOfAPipelineAreComparedWithoutTheirArguments() {
        let calls = [
            StepCall(method: "addFilter", types: ["AFilter"]),
            StepCall(method: "addValve", types: ["QPredicate", "BFilter"]),
        ]
        let has = { (text: String) in StalePipelinesFilter().hasSteps(text, calls) }
        XCTAssertTrue(
            has(
                "{ // addTap(No())\n addFilter(Shop.AFilter(0.1, f(2)))\n addValve(QPredicate(\"addTap(\"), BFilter<Int>(1)) }"
            ))
        XCTAssertFalse(has("addValve(QPredicate(), BFilter()); addFilter(AFilter())"))
        XCTAssertFalse(has("addFilter(AFilter()"))
    }
}
