// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// A small test tool, so that the packages have no test framework to download.
//
//     TEST(a_name_that_says_what_is_true) { CHECK_EQ(1 + 1, 2); }
//     int main() { return check::run(); }
#pragma once

#include <exception>
#include <functional>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace check {

struct Case {
    const char* name;
    std::function<void()> body;
};

inline std::vector<Case>& cases() {
    static std::vector<Case> all;
    return all;
}

inline int add(const char* name, std::function<void()> body) {
    cases().push_back({name, std::move(body)});
    return 0;
}

template <class T>
concept Shown = requires(std::ostream& out, const T& value) { out << value; };

template <class T>
void show(std::ostream& out, const T& value) {
    if constexpr (Shown<T>) {
        out << value;
    } else if constexpr (requires { value.begin(); }) {
        out << "[";
        for (const auto& item : value) {
            show(out, item);
            out << "; ";
        }
        out << "]";
    } else {
        out << "(a value)";
    }
}

[[noreturn]] inline void fail(const char* file, int line, const std::string& message) {
    throw std::runtime_error(std::string(file) + ":" + std::to_string(line) + ": " + message);
}

template <class A, class B>
void equal(const char* file, int line, const char* text, const A& got, const B& want) {
    if (got == want) return;
    std::ostringstream out;
    out << text << "\n    got  ";
    show(out, got);
    out << "\n    want ";
    show(out, want);
    fail(file, line, out.str());
}

inline int run() {
    int failed = 0;
    for (const Case& one : cases()) {
        try {
            one.body();
        } catch (const std::exception& error) {
            ++failed;
            std::cerr << "FAIL " << one.name << "\n  " << error.what() << "\n";
        }
    }
    std::cout << cases().size() - failed << " passed, " << failed << " failed\n";
    return failed == 0 ? 0 : 1;
}

}  // namespace check

#define TEST(name)                                                            \
    static void name();                                                       \
    [[maybe_unused]] static const int name##_added = check::add(#name, name); \
    static void name()
#define CHECK(condition)                                                            \
    do {                                                                            \
        if (!(condition)) check::fail(__FILE__, __LINE__, "not true: " #condition); \
    } while (false)
#define CHECK_EQ(got, ...) check::equal(__FILE__, __LINE__, #got, got, __VA_ARGS__)
#define CHECK_THROWS(type, text, ...)                                                               \
    do {                                                                                            \
        std::string message_ = "(nothing was thrown)";                                              \
        try {                                                                                       \
            __VA_ARGS__;                                                                            \
        } catch (const type& error_) {                                                              \
            message_ = std::string("thrown: ") + error_.what();                                     \
        }                                                                                           \
        if (message_.find("thrown: ") != 0 || message_.find(text) == std::string::npos)             \
            check::fail(__FILE__, __LINE__, std::string("wanted '") + text + "', got " + message_); \
    } while (false)
