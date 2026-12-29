// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Each shape that the compiler takes.
#pragma once

#include <algorithm>
#include <cmath>
#include <memory>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"

namespace shop::steps {

inline const std::string kGreeting = "Welcome";
constexpr const char* kTotal = "total";

/// A type of the files.
struct Tier {
    std::string name;
    std::string upper() const {
        std::string out = name;
        for (char& c : out) c = static_cast<char>(std::toupper(c));
        return out;
    }
};

inline double cents(double value) { return std::round(value * 100) / 100; }

struct CleanFilter : codeupipe::Filter {
    void call(codeupipe::Payload& p) const override {
        std::string email = p.get("email").as_string();
        std::ranges::transform(email, email.begin(),
                               [](char c) { return static_cast<char>(std::tolower(c)); });
        if (email.empty()) throw std::runtime_error("no email");
        p.insert("email", email);
    }
};

struct GreetFilter : codeupipe::Filter {
    void call(codeupipe::Payload& p) const override {
        const auto email = p.get("email").string_or("nobody");
        p.insert("greeting", kGreeting + ", " + email + " (" + Tier{"gold"}.upper() + ")");
        p.insert("length", kGreeting.size());
    }
};

/// A step that is used two times, with another key.
class AppendFilter : public codeupipe::Filter {
 public:
    AppendFilter(std::string key, codeupipe::Value value) : key_(std::move(key)), value_{std::move(value)} {}

    void call(codeupipe::Payload& p) const override {
        codeupipe::Value::List list;
        if (p.has(key_) && !p.get(key_).is_null()) {
            if (!p.get(key_).is_list()) throw std::runtime_error("'" + key_ + "' is not a list");
            list = p.get(key_).as_list();
        }
        list.push_back(value_);
        p.insert(key_, list);
    }

 private:
    std::string key_;
    codeupipe::Value value_;
};

struct CopyFilter final : codeupipe::Filter {
    std::string source;
    std::string target = "kept";
    explicit CopyFilter(const std::string& from_) : source(from_) {}

    void call(codeupipe::Payload& p) const final {
        p.insert(target, p.get(source));
        if (p.has(source)) p.remove(source);
    }
};

struct TotalFilter : codeupipe::Filter {
    std::vector<double> rates;
    int count;
    TotalFilter(std::vector<double> rates_, int count_ = 1) : rates(std::move(rates_)), count(count_) {}

    void call(codeupipe::Payload& p) const override {
        double total = p.get(shop::steps::kTotal).number_or(0);
        for (double rate : rates) total += rate * count;
        p.insert(kTotal, cents(total));
        p.insert("large", is_large(p));
    }

 private:
    static bool is_large(const codeupipe::Payload& given) { return given.get("total", 0).as_number() > 3; }
};

struct RatioFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        const double over = -payload.get("total").as_number();
        payload.insert("ratio", over < 0 ? 1 / over : 0.0);
        payload.insert("class", payload.get("large").bool_or(false) ? "big" : "small");
        payload.insert("seen", payload.get("qty", "none"));
    }
};

struct HasEmailPredicate : codeupipe::Predicate {
    bool test(const codeupipe::Payload& p) const override { return p.has("email"); }
};

struct CountTap : codeupipe::Tap {
    void observe(const codeupipe::Payload& p) const override {
        if (p.get("total").is_null()) throw std::runtime_error("no total");
    }
};

class InnerPipeline : public codeupipe::Pipeline {
 public:
    InnerPipeline() {
        const std::vector<double> rates = std::vector<double>{0.5, 1.25};
        add_tap(CountTap());
        add_filter(TotalFilter(rates, 2));
        add_filter(TotalFilter({1}));
        add_filter(RatioFilter{});
    }
};

struct TraceHook : codeupipe::Hook {
    std::string name;
    explicit TraceHook(std::string name_) : name(std::move(name_)) {}
    void before(std::string_view step, const codeupipe::Payload& payload) const override {
        if (step == name && payload.has("stop")) throw std::runtime_error("stopped at " + name);
    }
};

class EverythingPipeline : public codeupipe::Pipeline {
 public:
    EverythingPipeline() {
        observe(false);
        use_hook(TraceHook("InnerPipeline"));
        auto clean = CleanFilter();
        add_valve(HasEmailPredicate(), std::move(clean));
        this->add_valve(HasEmailPredicate(), GreetFilter());
        add_filter(AppendFilter("tags", "new"));
        add_filter(std::make_shared<shop::steps::AppendFilter>("tags", 7));
        add_filter(AppendFilter("other tags", codeupipe::Value::List{1, kTotal}));
        add_valve(codeupipe::KeyPredicate("note"), CopyFilter("note"));
        add_valve(codeupipe::KeyPredicate("qty", codeupipe::KeyType::number), CleanFilter());
        add_pipeline(InnerPipeline());
        add_tap(CountTap());
    }
};

}  // namespace shop::steps
