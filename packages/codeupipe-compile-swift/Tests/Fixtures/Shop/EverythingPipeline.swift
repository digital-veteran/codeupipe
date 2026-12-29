// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

struct CleanFilter: Filter {
    func call(_ payload: inout Payload) throws {
        guard let given = payload.get("email")?.string else { throw ShopError(description: "the email is not text") }
        let email = given.trimmingCharacters(in: .whitespaces).lowercased()
        if email.isEmpty { throw ShopError(description: "no email") }
        payload.insert("email", email)
    }
}

internal struct GreetFilter: Filter {
    func call(_ payload: inout Payload) {
        let email = payload.get("email")?.string ?? "nobody"
        payload.insert(
            "greeting",
            Shop.GREETING + ", \(email)"
                + " (\(Tier(name: "gold")))"
        )
        payload.insert("length", GREETING.count)
        payload.insert("half", 7 / 2)
    }
}

/// A step that is used more than one time, with another key.
struct AppendFilter: Filter {
    private let key: String
    private let value: Value

    init(_ key: String, _ value: Value) {
        self.key = key
        self.value = value
    }

    func call(_ payload: inout Payload) throws {
        var list: [Value] = []
        if payload.has(key) && payload.get(key) != nil {
            guard let old = payload.get(key)?.list else { throw ShopError(description: "'\(key)' is not a list") }
            list += old
        }
        list.append(value)
        payload.insert(self.key, list)
    }
}

final class CopyFilter: Filter {
    let source: String
    private let target: String = "kept"

    init(from source: String) { self.source = source }

    func call(_ payload: inout Payload) {
        if let value = payload.get(source) { payload.insert(target, value) } else { payload.insert(target, nil) }
        if payload.has(source) { payload.remove(source) }
    }
}

struct TotalFilter: Filter {
    let rates: [Double]
    var count: Int = 1

    private static let limit = 3.0

    func call(_ payload: inout Payload) {
        var total = payload.get(Keys.total)?.number ?? 0
        for rate in rates { total += rate * Double(count) }
        payload.insert(Keys.total, total.cents())
        payload.insert("large", isLarge(payload))
        mark(&payload, with: "+")
    }

    private func isLarge(_ given: Payload) -> Bool { given.get("total", 0).number! > TotalFilter.limit }

    private func mark(_ given: inout Payload, with sign: String) {
        given.insert("mark", given.get("mark", "").string! + sign)
    }
}

struct RatioFilter: Filter {
    func call(_ payload: inout Payload) {
        let over = -payload.get("total")!.number!
        payload.insert("ratio", over < 0 ? 1 / over : 0.0)
        payload.insert("class", payload.get("large")?.bool ?? false ? "big" : "small")
        payload.insert("seen", payload.get("qty", "none"))
        payload.insert("sizes", ["a": [1, 2.5], "b": nil])
        switch payload.get("note") {
        case .none: payload.insert("kind", "absent")
        case .some(.null): payload.insert("kind", "null")
        case .some(let other): payload.insert("kind", "\(other)")
        }
    }
}

struct HasEmailPredicate: Codeupipe.Predicate {
    func test(_ payload: Payload) -> Bool {
        return payload.has("email")
    }
}

struct CountTap: Tap {
    func observe(_ payload: Payload) throws {
        if payload.get("total") == nil { throw ShopError(description: "no total") }
    }
}

final class InnerPipeline: Pipeline, @unchecked Sendable {
    override init() {
        super.init()
        let rates = [0.5, 1.25]
        addTap(CountTap())
        addFilter(TotalFilter(rates: rates, count: 2))
        addFilter(TotalFilter(rates: [1.0]))
        addFilter(RatioFilter())
    }
}

struct TraceHook: Hook {
    let name: String

    func before(_ step: String, _ payload: Payload) throws {
        if step == name && payload.has("stop") { throw ShopError(description: "stopped at \(name)") }
    }
}

public final class EverythingPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        observe(timing: false)
        useHook(TraceHook(name: "InnerPipeline"))
        let clean = CleanFilter()
        addValve(HasEmailPredicate(), clean)
        self.addValve(HasEmailPredicate(), GreetFilter())
        addFilter(AppendFilter(Keys.tags, "new"))
        addFilter(Shop.AppendFilter("tags", 7))
        addFilter(AppendFilter("other tags", [1, .string(Keys.total)]))
        addValve(KeyPredicate("note"), CopyFilter(from: "note"))
        addValve(KeyPredicate("qty", .number), CleanFilter())
        addPipeline(InnerPipeline())
        addTap(CountTap())
    }
}
