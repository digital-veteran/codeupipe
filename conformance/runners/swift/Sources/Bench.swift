// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Times the scenarios as the runners of the other languages do, so that conformance/bench.py can put the numbers side by
/// side.
enum Bench {
    private static let runs = 20_000
    private static let repeats = 5
    private static let keys = (0..<10).map { "k\($0)" }

    @inline(never)
    private static func write(_ data: inout [String: Double], _ key: String) {
        data[key] = (data[key] ?? 0) + 1
    }

    /// The reference workload: ten map writes behind ten function calls, with no framework.
    // cup: allow-plain the reference has no framework
    @inline(never)
    private static func reference() -> Int {
        var data = ["a": 1.0]
        for key in keys { write(&data, key) }
        return data.count
    }

    // cup: allow-plain the clock around a run cannot be a step of it
    private static func seconds(_ work: () throws -> Int) rethrows -> Double {
        var kept = 0
        let time = try ContinuousClock().measure { for _ in 0..<runs { kept &+= try work() } }
        precondition(kept > 0)
        return Double(time.components.seconds) + Double(time.components.attoseconds) / 1e18
    }

    /// Microseconds for one run (the best of the repeats), and the time relative to the reference (the median).
    static func measure(_ pipeline: Pipeline, _ input: Payload) throws -> [String: Value] {
        let work = { try pipeline.run(input).toDict().count }
        _ = try seconds(work)
        let times = try (0..<repeats).map { _ in (seconds(reference), try seconds(work)) }
        return [
            "us_per_run": .number(times.map(\.1).min()! / Double(runs) * 1e6),
            "relative": .number(times.map { $0.1 / $0.0 }.sorted()[repeats / 2]),
            "output": .map(try pipeline.run(input).toDict()),
        ]
    }
}
