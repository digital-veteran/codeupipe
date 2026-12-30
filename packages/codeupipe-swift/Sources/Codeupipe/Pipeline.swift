// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// PipelineOf runs steps in order, on data of the type P. P is a struct: Swift copies it.
///
/// A named pipeline is a class of your own that adds its steps when it is made. Its label is its name:
///
///     final class PricingPipeline: Pipeline, @unchecked Sendable {
///         override init() {
///             super.init()
///             addFilter(DiscountFilter(rate: 0.1))
///             addValve(AtLeastPredicate(key: "qty", minimum: 10), MarkBulkFilter())
///             addTap(AuditTap())
///         }
///     }
///
/// Add the steps before the first run. A Pipeline can then be run from many threads at the same time, and each run writes
/// into a State of its own. This is why it is Sendable, and "unchecked": Swift cannot see that the steps no longer change.
open class PipelineOf<P: Sendable>: @unchecked Sendable {
    private var steps: [Step<P>] = []
    private var uses: [String: Int] = [:]
    private var hooks: [Watcher<P>] = []
    private let runs = Runs()
    private var timing = false
    private var lineage = false

    public init() {}

    public final func addFilter(_ filter: some FilterOf<P>) { push(labelOf(filter), .filter(filter)) }

    public final func addFilter(_ filter: some AsyncFilterOf<P>) { push(labelOf(filter), .asyncFilter(filter)) }

    /// The filter runs only when the predicate is true. The label is that of the filter.
    public final func addValve(_ predicate: some PredicateOf<P>, _ filter: some FilterOf<P>) {
        push(labelOf(filter), .valve(predicate, filter))
    }

    public final func addValve(_ predicate: some PredicateOf<P>, _ filter: some AsyncFilterOf<P>) {
        push(labelOf(filter), .asyncValve(predicate, filter))
    }

    public final func addTap(_ tap: some TapOf<P>) { push(labelOf(tap), .tap(tap)) }

    public final func addTap(_ tap: some AsyncTapOf<P>) { push(labelOf(tap), .asyncTap(tap)) }

    /// The nested pipeline is one step, with a State of its own.
    public final func addPipeline(_ pipeline: PipelineOf<P>) {
        let isPlain = type(of: pipeline) == PipelineOf<P>.self
        push(isPlain ? "Pipeline" : labelOf(pipeline), .nested(pipeline))
    }

    public final func useHook(_ hook: some HookOf<P>) { hooks.append(.sync(hook)) }

    public final func useHook(_ hook: some AsyncHookOf<P>) { hooks.append(.async(hook)) }

    /// Turns timing (the time of each step, in State) and lineage (labels on the data) on or off. Both are off by default.
    /// A type of your own keeps lineage only if it is ``Stamped``.
    public final func observe(timing: Bool = true, lineage: Bool = false) {
        self.timing = timing
        self.lineage = lineage
    }

    /// The label of each step, in order.
    public final var labels: [String] { steps.map(\.label) }

    /// The State of the run that started last, once it has ended.
    public final var state: State { runs.last }

    /// Runs the steps in order on a copy of `input`, and gives the result.
    ///
    /// An error of a Filter stops the run: the Hooks see it, and run throws it. An error of a Tap is recorded in State and
    /// the run goes on. A pipeline with an async step or Hook is refused with ``AsyncStepInSyncRun`` before a step runs.
    public final func run(_ input: P) throws -> P {
        var state = State()
        return try run(input, state: &state)
    }

    /// The same run, which writes what happened into `state`. A caller with more than one run at a time gives each its own.
    public final func run(_ input: P, state: inout State) throws -> P {
        if let label = firstAsync() { throw AsyncStepInSyncRun(label: label) }
        let ticket = runs.start()
        state = State()
        defer { runs.end(ticket, state) }

        var payload = input
        try tell { try $0.before("", payload) }
        for step in steps {
            if case .tap(let tap) = step.work {
                do { try tap.observe(payload) } catch { state.errors.append(StepFailure(label: step.label, error: error)) }
                state.executed.append(step.label)
                continue
            }
            let started = timing ? ContinuousClock.now : nil
            // A Hook that throws in before or after fails the step, as in the other runtimes.
            do {
                try tell { try $0.before(step.label, payload) }
                let ran = try perform(step.work, &payload)
                record(step.label, ran, &state)
                try tell { try $0.after(step.label, payload) }
            } catch {
                if let started { state.timings[step.label] = .now - started }
                // The failing step first, then the pipeline: onError fires at both levels, as before and after do.
                try tell { try $0.onError(step.label, error, payload) }
                try tell { try $0.onError("", error, payload) }
                throw error
            }
            finish(step.label, started, &payload, &state)
        }
        try tell { try $0.after("", payload) }
        return payload
    }

    /// The same run, for a pipeline with async steps or Hooks. It takes sync ones too, and runs one step at a time.
    public final func runAsync(_ input: P) async throws -> P {
        var state = State()
        return try await runAsync(input, state: &state)
    }

    /// The run ends when a step throws a CancellationError: that is not a failure of a step, so no Hook is told, and a Tap
    /// does not keep it.
    public final func runAsync(_ input: P, state: inout State) async throws -> P {
        let ticket = runs.start()
        state = State()
        defer { runs.end(ticket, state) }

        var payload = input
        for hook in hooks { try await hook.before("", payload) }
        for step in steps {
            if let observe = tapOf(step.work) {
                do { try await observe(payload) } catch let error where !(error is CancellationError) {
                    state.errors.append(StepFailure(label: step.label, error: error))
                }
                state.executed.append(step.label)
                continue
            }
            let started = timing ? ContinuousClock.now : nil
            do {
                for hook in hooks { try await hook.before(step.label, payload) }
                let ran = try await performAsync(step.work, &payload)
                record(step.label, ran, &state)
                for hook in hooks { try await hook.after(step.label, payload) }
            } catch {
                if let started { state.timings[step.label] = .now - started }
                if error is CancellationError { throw error }
                for hook in hooks { try await hook.onError(step.label, error, payload) }
                for hook in hooks { try await hook.onError("", error, payload) }
                throw error
            }
            finish(step.label, started, &payload, &state)
        }
        for hook in hooks { try await hook.after("", payload) }
        return payload
    }

    /// Gives false when a Valve skips its Filter. A nested pipeline gives new data: a failure inside leaves this as it was.
    private func perform(_ work: Work<P>, _ payload: inout P) throws -> Bool {
        switch work {
        case .filter(let filter): try filter.call(&payload)
        case .valve(let predicate, let filter):
            guard try predicate.test(payload) else { return false }
            try filter.call(&payload)
        case .nested(let pipeline): payload = try pipeline.run(payload)
        case .tap, .asyncFilter, .asyncValve, .asyncTap: break  // run refuses them, or does them itself
        }
        return true
    }

    private func performAsync(_ work: Work<P>, _ payload: inout P) async throws -> Bool {
        switch work {
        case .asyncFilter(let filter): try await filter.call(&payload)
        case .asyncValve(let predicate, let filter):
            guard try predicate.test(payload) else { return false }
            try await filter.call(&payload)
        case .nested(let pipeline): payload = try await pipeline.runAsync(payload)
        default: return try perform(work, &payload)
        }
        return true
    }

    private func tapOf(_ work: Work<P>) -> ((P) async throws -> Void)? {
        switch work {
        case .tap(let tap): { try tap.observe($0) }
        case .asyncTap(let tap): { try await tap.observe($0) }
        default: nil
        }
    }

    private func tell(_ event: (any HookOf<P>) throws -> Void) throws {
        for case .sync(let hook) in hooks { try event(hook) }
    }

    private func record(_ label: String, _ ran: Bool, _ state: inout State) {
        if ran { state.executed.append(label) } else { state.skipped.append(label) }
    }

    private func finish(_ label: String, _ started: ContinuousClock.Instant?, _ payload: inout P, _ state: inout State) {
        if let started { state.timings[label] = .now - started }
        if lineage, var stamped = payload as? any Stamped {
            stamped.stamp(label)
            payload = stamped as! P
        }
    }

    /// The label of the first step or Hook that can wait, also in a nested pipeline.
    private func firstAsync() -> String? {
        for case .async(let hook) in hooks { return labelOf(hook) }
        for step in steps {
            switch step.work {
            case .asyncFilter, .asyncValve, .asyncTap: return step.label
            case .nested(let pipeline): if let label = pipeline.firstAsync() { return label }
            default: break
            }
        }
        return nil
    }

    /// The second use of a label in one pipeline is "AddFilter#2".
    private func push(_ label: String, _ work: Work<P>) {
        let count = uses[label, default: 0] + 1
        uses[label] = count
        steps.append(Step(label: count > 1 ? "\(label)#\(count)" : label, work: work))
    }
}

extension Watcher {
    func before(_ step: String, _ payload: P) async throws {
        switch self {
        case .sync(let hook): try hook.before(step, payload)
        case .async(let hook): try await hook.before(step, payload)
        }
    }

    func after(_ step: String, _ payload: P) async throws {
        switch self {
        case .sync(let hook): try hook.after(step, payload)
        case .async(let hook): try await hook.after(step, payload)
        }
    }

    func onError(_ step: String, _ error: any Error, _ payload: P) async throws {
        switch self {
        case .sync(let hook): try hook.onError(step, error, payload)
        case .async(let hook): try await hook.onError(step, error, payload)
        }
    }
}

/// Pipeline runs steps in order on a ``Payload``.
public typealias Pipeline = PipelineOf<Payload>
