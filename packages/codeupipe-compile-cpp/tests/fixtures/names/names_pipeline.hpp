// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Names and types that are easy to mix up. Each step writes what a wrong choice would change.
#pragma once

#include <string>

#include "codeupipe/codeupipe.hpp"

/// Methods with the names of the standard library, that give other types.
struct Bag {
    int empty() const { return 3; }
    bool size() const { return true; }
};

inline bool half(int) { return true; }
inline double half(double value) { return value / 2; }

namespace shop::rates {
constexpr double low = 0.5;
}

struct HiddenFilter : codeupipe::Filter {
    std::string key = "member";
    double rate = 3;
    bool on = true;

    void call(codeupipe::Payload& payload) const override {
        const std::string key = "local";
        payload.insert(this->key, key);
        {
            const bool rate = true;
            payload.insert("inner", rate);
        }
        payload.insert("outer", rate);
        double one = 1, on = 2;
        payload.insert("list", on + one);
        payload.insert("second", on);
    }
};

struct OtherTypesFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        payload.insert("empty", Bag().empty());
        payload.insert("size", Bag().size());
        payload.insert("half", half(5.0) * shop::rates::low);
        payload.insert("text size", std::string("four").size());
    }
};

struct CountFilter : codeupipe::Filter {
    double count;
    explicit CountFilter(double count_) : count(count_) {}
    void call(codeupipe::Payload& payload) const override { payload.insert("count", count); }
};

/// Keys that cannot be the name of a field.
struct WordsFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        payload.insert("decltype", 1);
        payload.insert("Value", "a");
        payload.insert("EOF", nullptr);
        payload.insert("a b", 1);
        payload.insert("a_b", 2);
    }
};

struct NamesPipeline : codeupipe::Pipeline {
    NamesPipeline() {
        const float count = 0.1;  // not 0.1 as a double
        add_filter(HiddenFilter());
        add_filter(OtherTypesFilter());
        add_filter(CountFilter(count));
        add_filter(WordsFilter());
    }
};
