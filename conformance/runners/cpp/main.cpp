// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The C++ conformance runner: it runs the cases and reports what happened.
//
//     cup-runner <target> < cases.json > results.json
//
//     run         the Pipeline of packages/codeupipe-cpp
//     bench:run   the same, timed on the scenarios of conformance/bench
//
// The runner never judges: conformance/run.py compares the results of every target with the same
// expectations.
#include <functional>
#include <iostream>
#include <iterator>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>

#include "bench.hpp"
#include "codeupipe/codeupipe.hpp"
#include "cup_ops/cup_ops.hpp"
#include "cup_syntax/json.hpp"

using codeupipe::Payload;
using codeupipe::Pipeline;
using codeupipe::State;
using codeupipe::Value;

namespace {

/// A case that this runner cannot express. It is reported, never judged.
struct Unsupported : std::runtime_error {
    using std::runtime_error::runtime_error;
};

// cup: allow-plain the entry of the runner: it reads the JSON of a case
const Value& field(const Value& spec, const std::string& name) {
    const auto found = spec.as_map().find(name);
    if (found == spec.as_map().end()) throw Unsupported("the step has no '" + name + "'");
    return found->second;
}

bool is_true(const Value& spec, const std::string& name) {
    const auto found = spec.as_map().find(name);
    return found != spec.as_map().end() && found->second == Value(true);
}

std::string text(const Value& spec, const std::string& name) { return field(spec, name).as_string(); }

using FilterPtr = std::shared_ptr<const codeupipe::Filter>;

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
FilterPtr filter_of(const Value& spec, cup_ops::Sink* sink) {
    using namespace cup_ops;
    if (is_true(spec, "async")) throw Unsupported("the C++ runtime has no async steps");
    const std::string op = text(spec, "op");
    if (op == "set") return std::make_shared<SetFilter>(text(spec, "key"), field(spec, "value"));
    if (op == "mutate") return std::make_shared<MutateFilter>(text(spec, "key"), field(spec, "value"));
    if (op == "append") return std::make_shared<AppendFilter>(text(spec, "key"), field(spec, "value"));
    if (op == "copy") return std::make_shared<CopyFilter>(text(spec, "from"), text(spec, "to"));
    if (op == "add") return std::make_shared<AddFilter>(text(spec, "key"), field(spec, "by").as_number());
    if (op == "remove") return std::make_shared<RemoveFilter>(text(spec, "key"));
    if (op == "merge") return std::make_shared<MergeFilter>(field(spec, "value").as_map());
    if (op == "has") return std::make_shared<HasFilter>(text(spec, "key"), text(spec, "to"));
    if (op == "fail") return std::make_shared<FailFilter>(text(spec, "message"));
    if (op == "run_again") return std::make_shared<RunAgainFilter>(sink, field(spec, "input").as_map());
    if (op == "to_dict") return std::make_shared<ToDictFilter>(text(spec, "to"));
    if (op == "fork")
        return std::make_shared<ForkFilter>(text(spec, "key"), field(spec, "value"), text(spec, "to"));
    throw Unsupported("unknown filter op '" + op + "'");
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
std::shared_ptr<const codeupipe::Tap> tap_of(const Value& spec, cup_ops::Sink* sink) {
    if (is_true(spec, "async")) throw Unsupported("the C++ runtime has no async steps");
    const std::string op = text(spec, "op");
    if (op == "record") return std::make_shared<cup_ops::RecordTap>(sink, text(spec, "key"));
    if (op == "fail") return std::make_shared<cup_ops::FailTap>(text(spec, "message"));
    if (op == "noop") return std::make_shared<cup_ops::NoopTap>();
    throw Unsupported("unknown tap op '" + op + "'");
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
std::shared_ptr<const codeupipe::Predicate> predicate_of(const Value& when) {
    using codeupipe::KeyType;
    static const std::map<std::string, KeyType> types{
        {"null", KeyType::null},     {"bool", KeyType::boolean}, {"number", KeyType::number},
        {"string", KeyType::string}, {"list", KeyType::list},    {"map", KeyType::map}};
    const std::string op = text(when, "op"), key = text(when, "key");
    if (op == "equals") return std::make_shared<cup_ops::EqualsPredicate>(key, field(when, "value"));
    if (op == "truthy") return std::make_shared<cup_ops::TruthyPredicate>(key);
    if (op == "key") {
        if (!when.as_map().contains("type")) return std::make_shared<codeupipe::KeyPredicate>(key);
        return std::make_shared<codeupipe::KeyPredicate>(key, types.at(text(when, "type")));
    }
    throw Unsupported("unknown valve op '" + op + "'");
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
void build(const Value::List& steps, Pipeline& pipeline, cup_ops::Sink* sink) {
    for (const Value& spec : steps) {
        const std::string kind = text(spec, "kind");
        if (kind == "filter") {
            pipeline.add_filter(filter_of(spec, sink));
        } else if (kind == "tap") {
            pipeline.add_tap(tap_of(spec, sink));
        } else if (kind == "valve") {
            pipeline.add_valve(predicate_of(field(spec, "when")), filter_of(field(spec, "filter"), sink));
        } else if (kind == "pipeline") {
            cup_ops::NestedPipeline inner;
            build(field(spec, "steps").as_list(), inner, sink);
            pipeline.add_pipeline(std::move(inner));
        } else {
            throw Unsupported("unknown step kind '" + kind + "'");
        }
    }
}

/// The name that the case gives to the step with this label. The cases name their steps, and the runtime
/// reports labels (conformance/API.md). A label that is not of a step stays as it is, and fails the
/// comparison.
using Names = std::map<std::string, std::string>;

std::string name_of(const Names& names, const std::string& label) {
    const auto found = names.find(label);
    return found == names.end() ? label : found->second;
}

// cup: allow-plain the entry of the runner: it reports what a run did
Value::Map report(const State& state, const Names& names) {
    Value::List executed, skipped, errors;
    for (const std::string& label : state.executed()) executed.push_back(name_of(names, label));
    for (const std::string& label : state.skipped()) skipped.push_back(name_of(names, label));
    for (const codeupipe::StepFailure& failure : state.errors())
        errors.push_back(name_of(names, failure.label));
    return {{"executed", executed}, {"skipped", skipped}, {"errors", errors}};
}

// cup: allow-plain the entry of the runner: it plays one case
Value::Map run_case(const Value& spec) {
    cup_ops::Sink sink;
    const Value::List& steps = field(spec, "steps").as_list();
    cup_ops::NestedPipeline pipeline;
    build(steps, pipeline, &sink);
    Names names;
    const std::vector<std::string> labels = pipeline.labels();
    for (std::size_t i = 0; i < labels.size(); ++i) names[labels[i]] = text(steps[i], "name");

    cup_ops::RecordHook::Events events;
    const bool hooks = is_true(spec, "hooks");
    if (hooks) pipeline.use_hook(cup_ops::RecordHook(&events));

    // A run_again step runs this pipeline again, as the other runners do.
    sink.run_again = [&](const Value::Map& input) {
        State state;
        pipeline.run(input, state);
        sink.inner_states.push_back(state);
    };

    const Payload input(field(spec, "input").as_map());
    Value::Map result{{"id", field(spec, "id")}};
    State given;
    const bool gives = is_true(spec, "given_state");
    try {
        result["output"] = (gives ? pipeline.run(input, given) : pipeline.run(input)).to_dict();
    } catch (const std::exception& error) {
        result["error"] = error.what();
    }
    result["pipeline_state"] = report(pipeline.state(), names);
    result["state"] = gives ? report(given, names) : report(pipeline.state(), names);
    Value::List inner;
    for (const State& state : sink.inner_states) inner.push_back(report(state, names));
    result["inner_states"] = inner;
    result["taps"] = sink.taps;
    if (hooks) {
        Value::List told;
        for (const auto& [kind, step] : events) told.push_back(kind + ":" + name_of(names, step));
        result["hooks"] = told;
    }
    result["input_after"] = input.to_dict();
    return result;
}

// cup: allow-plain the entry of the runner: it times one scenario
Value::Map bench_case(const Value& spec) {
    cup_ops::Sink sink;
    Pipeline pipeline;
    build(field(spec, "steps").as_list(), pipeline, &sink);
    if (spec.as_map().contains("hooks")) pipeline.use_hook(cup_ops::NoopHook());
    Value::Map result = bench::measure(pipeline, field(spec, "input").as_map());
    result["id"] = field(spec, "id");
    return result;
}

}  // namespace

// cup: allow-plain the entry of the runner
int main(int argc, char** argv) {
    const std::string target = argc > 1 ? argv[1] : "";
    if (target != "run" && target != "bench:run") {
        std::cerr << "unknown target '" << target << "'. The targets are: run, bench:run\n";
        return 2;
    }
    try {
        const std::string input{std::istreambuf_iterator<char>(std::cin), {}};
        const Value cases = cup_syntax::JsonReader::read(input);
        Value::List results;
        for (const Value& spec : cases.as_list()) {
            try {
                results.push_back(target == "run" ? run_case(spec) : bench_case(spec));
            } catch (const Unsupported& reason) {
                results.push_back(Value::Map{{"id", field(spec, "id")}, {"unsupported", reason.what()}});
            }
        }
        std::cout << Value(results) << "\n";
    } catch (const std::exception& error) {
        std::cerr << "cannot play the cases: " << error.what() << "\n";
        return 2;
    }
    return 0;
}
