// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The compiled pipelines of tests/expected give what the pipelines of tests/fixtures give.
#include <map>
#include <optional>
#include <sstream>
#include <string>
#include <vector>

#include "check.hpp"
#include "codeupipe/codeupipe.hpp"
#include "expected/everything.hpp"
#include "expected/ledger.hpp"
#include "expected/pricing.hpp"
#include "fixtures/everything/everything_pipeline.hpp"
#include "fixtures/ledger/ledger_pipeline.hpp"
#include "fixtures/pricing/pricing_pipeline.hpp"

using codeupipe::Payload;
using Lines = std::vector<std::string>;

template <class T>
static void show(std::ostream& out, const char* key, const std::optional<T>& field) {
    if constexpr (requires { codeupipe::Value(*field); }) {
        if (field) out << key << "=" << codeupipe::Value(*field) << " ";
    } else {
        if (field) out << key << "=" << *field << " ";
    }
}

static std::string message_of(const std::exception_ptr& error) { return codeupipe::error_message(error); }

// What a run did, as lines: the state, the events, and the result or the error.
struct Seen {
    Lines lines;

    void state(const auto& executed, const auto& skipped, const auto& errors, const auto& timings) {
        for (const std::string& one : executed) lines.push_back("executed " + one);
        for (const std::string& one : skipped) lines.push_back("skipped " + one);
        for (const auto& one : errors) lines.push_back(one.label + " failed: " + message_of(one.error));
        for (const auto& [label, time] : timings) lines.push_back("timed " + label);
    }
    std::string text() const {
        std::string out;
        for (const std::string& line : lines) out += line + "\n";
        return out;
    }
};

struct EventHook : codeupipe::Hook {
    Lines& lines;
    explicit EventHook(Lines& lines_) : lines(lines_) {}
    void before(std::string_view step, const Payload&) const override {
        lines.push_back("before " + std::string(step));
    }
    void after(std::string_view step, const Payload&) const override {
        lines.push_back("after " + std::string(step));
    }
    void on_error(std::string_view step, std::exception_ptr error, const Payload&) const override {
        lines.push_back("error " + std::string(step) + ": " + message_of(error));
    }
};

template <class Base, class Data>
struct Events : Base {
    Lines& lines;
    explicit Events(Lines& lines_) : lines(lines_) {}
    void before(std::string_view step, const Data&) const override {
        lines.push_back("before " + std::string(step));
    }
    void after(std::string_view step, const Data&) const override {
        lines.push_back("after " + std::string(step));
    }
    void on_error(std::string_view step, std::exception_ptr error, const Data&) const override {
        lines.push_back("error " + std::string(step) + ": " + message_of(error));
    }
};

template <class P>
static std::string live(const Payload& input, const Lines& keys) {
    Seen seen;
    P pipeline;
    pipeline.use_hook(EventHook(seen.lines));
    pipeline.observe(true);
    codeupipe::State state;
    std::string result;
    try {
        const Payload out = pipeline.run(input, state);
        std::ostringstream text;
        for (const std::string& key : keys) {
            if (out.has(key)) text << key << "=" << out.get(key) << " ";
        }
        result = text.str();
    } catch (...) {
        result = message_of(std::current_exception());
    }
    seen.state(state.executed(), state.skipped(), state.errors(), state.timings());
    seen.lines.push_back(result);
    return seen.text();
}

template <class Observer, class State, class Data>
static std::string compiled(const Data& input, auto run_observed, auto run, auto fields) {
    Seen seen;
    const Events<Observer, Data> events(seen.lines);
    State state;
    state.timing = true;
    state.executed = {"of another run"};
    const auto print = [&](const Data& data) {
        std::ostringstream out;
        fields(out, data);
        return out.str();
    };
    const auto result = [&](auto work) {
        try {
            return print(work());
        } catch (...) {
            return message_of(std::current_exception());
        }
    };
    const std::string before = print(input);
    const std::string watched = result([&] { return run_observed(input, state, {&events}); });
    CHECK_EQ(result([&] { return run(input); }), watched);
    CHECK_EQ(print(input), before);
    seen.state(state.executed, state.skipped, state.errors, state.timings);
    seen.lines.push_back(watched);
    return seen.text();
}

TEST(pricing) {
    for (const auto& [price, qty] :
         std::vector<std::pair<double, std::optional<double>>>{{100, 12}, {50, 2}, {9.99, {}}}) {
        Payload payload({{"price", price}});
        compiled_pricing::PricingData data;
        data.price = price;
        if (qty) {
            payload.insert("qty", *qty);
            data.qty = qty;
        }
        const std::string got = compiled<compiled_pricing::Observer, compiled_pricing::State>(
            data, compiled_pricing::run_observed, compiled_pricing::run, [](auto& out, const auto& all) {
                show(out, "price", all.price);
                show(out, "qty", all.qty);
                show(out, "bulk", all.bulk);
            });
        CHECK_EQ(got, live<PricingPipeline>(payload, {"price", "qty", "bulk"}));
    }
}

TEST(ledger) {
    for (const std::optional<double> total :
         {std::optional<double>(4), std::optional<double>(40), std::optional<double>()}) {
        Payload payload({{"owner", "Ada"}, {"other", codeupipe::Value::List{1, nullptr}}});
        compiled_ledger::LedgerData data;
        data.owner = compiled_ledger::Value("Ada");
        data.cup_other = {{"other", compiled_ledger::Value::List{1, nullptr}}};
        if (total) {
            payload.insert("total", *total);
            data.total = total;
        }
        const std::string got = compiled<compiled_ledger::Observer, compiled_ledger::State>(
            data, compiled_ledger::run_observed, compiled_ledger::run, [](auto& out, const auto& all) {
                show(out, "total", all.total);
                show(out, "owner", all.owner);
                show(out, "draft", all.draft);
                show(out, "stamp", all.stamp);
                show(out, "count", all.count);
                show(out, "empty", all.empty);
            });
        CHECK_EQ(got, live<LedgerPipeline>(payload, {"total", "owner", "draft", "stamp", "count", "empty"}));
    }
}

TEST(everything) {
    const std::vector<Payload> inputs{
        Payload(),
        Payload({{"email", "Ada@Example.com"}, {"note", nullptr}, {"qty", "3"}}),
        Payload({{"email", "A"}, {"note", codeupipe::Value::Map{{"a", true}}}, {"qty", 3}, {"total", 2.5}}),
        Payload({{"email", ""}}),
        Payload({{"tags", "one"}}),
        Payload({{"tags", codeupipe::Value::List{"one"}}, {"stop", 1}}),
        Payload({{"qty", 2}}),
    };
    for (const Payload& payload : inputs) {
        compiled_everything::EverythingData data;
        if (payload.has("email")) data.email = payload.get("email").as_string();
        if (payload.has("total")) data.total = payload.get("total").as_number();
        if (payload.has("stop")) data.stop = compiled_everything::Value(1);
        if (payload.has("note")) {
            data.note = compiled_everything::Value();
            if (payload.get("note").is_map()) data.note = compiled_everything::Value::Map{{"a", true}};
        }
        if (payload.get("qty").is_number()) data.qty = payload.get("qty").as_number();
        if (payload.get("qty").is_string()) data.qty = payload.get("qty").as_string();
        if (payload.get("tags").is_string()) data.tags = compiled_everything::Value("one");
        if (payload.get("tags").is_list()) data.tags = compiled_everything::Value::List{"one"};
        const std::string got = compiled<compiled_everything::Observer, compiled_everything::State>(
            data, compiled_everything::run_observed, compiled_everything::run,
            [](auto& out, const auto& all) {
                show(out, "email", all.email);
                show(out, "greeting", all.greeting);
                show(out, "length", all.length);
                show(out, "tags", all.tags);
                show(out, "other tags", all.other_tags);
                show(out, "note", all.note);
                show(out, "kept", all.kept);
                show(out, "total", all.total);
                show(out, "large", all.large);
                show(out, "ratio", all.ratio);
                show(out, "class", all.class_);
                show(out, "seen", all.seen);
            });
        CHECK_EQ(got, live<shop::steps::EverythingPipeline>(
                          payload, {"email", "greeting", "length", "tags", "other tags", "note", "kept",
                                    "total", "large", "ratio", "class", "seen"}));
    }
}

int main() { return check::run(); }
