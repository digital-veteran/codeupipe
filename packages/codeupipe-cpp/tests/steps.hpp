// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Steps that the tests share.
#pragma once

#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"

using Labels = std::vector<std::string>;

struct SetFilter : codeupipe::Filter {
    std::string key;
    codeupipe::Value value;
    SetFilter(std::string k, codeupipe::Value v) : key(std::move(k)), value(std::move(v)) {}
    void call(codeupipe::Payload& payload) const override { payload.insert(key, value); }
};

struct AddFilter : codeupipe::Filter {
    double by;
    explicit AddFilter(double n) : by(n) {}
    void call(codeupipe::Payload& payload) const override {
        payload.insert("n", payload.get("n").number_or(0) + by);
    }
};

struct FailFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        payload.insert("half", true);
        throw std::out_of_range("boom");
    }
};

struct FailTap : codeupipe::Tap {
    void observe(const codeupipe::Payload&) const override { throw std::runtime_error("sink down"); }
};

struct SeenTap : codeupipe::Tap {
    std::vector<codeupipe::Payload>* seen;
    explicit SeenTap(std::vector<codeupipe::Payload>* s) : seen(s) {}
    void observe(const codeupipe::Payload& payload) const override { seen->push_back(payload); }
};

struct FlagPredicate : codeupipe::Predicate {
    bool test(const codeupipe::Payload& payload) const override { return payload.get("flag").bool_or(false); }
};

struct RecordHook : codeupipe::Hook {
    Labels* events;
    explicit RecordHook(Labels* e) : events(e) {}
    void before(std::string_view step, const codeupipe::Payload&) const override { add("before:", step); }
    void after(std::string_view step, const codeupipe::Payload&) const override { add("after:", step); }
    void on_error(std::string_view step, std::exception_ptr error,
                  const codeupipe::Payload& p) const override {
        add("error:",
            std::string(step) + "|" + codeupipe::error_message(error) + (p.has("half") ? "|half" : ""));
    }

 private:
    void add(const char* kind, std::string_view step) const { events->push_back(kind + std::string(step)); }
};
