// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <array>
#include <chrono>
#include <cstddef>
#include <map>
#include <string>

#include "codeupipe/codeupipe.hpp"

// The bench mode times the scenarios as the Python, Rust and Go runners do, so that conformance/bench.py can
// put the numbers side by side.
namespace bench {

constexpr int runs = 20'000;
constexpr int repeats = 5;

// Keeps a result, so that the compiler cannot drop the work.
inline volatile std::size_t kept;

// Not inlined, as in the other runners: the reference is ten function calls.
#if defined(_MSC_VER)
__declspec(noinline)
#else
__attribute__((noinline))
#endif
inline void
write(std::map<std::string, double>& data, const std::string& key) {
    data[key] += 1;
}

/// The reference workload: ten map writes behind ten function calls, with no framework.
// cup: allow-plain the reference has no framework
inline void reference() {
    static const std::array<std::string, 10> keys{"k0", "k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8", "k9"};
    std::map<std::string, double> data{{"a", 1}};
    for (const std::string& key : keys) write(data, key);
    kept = data.size();
}

template <class Work>
// cup: allow-plain the clock around a run cannot be a step of it
double seconds(Work work) {
    const auto started = std::chrono::steady_clock::now();
    for (int i = 0; i < runs; ++i) work();
    return std::chrono::duration<double>(std::chrono::steady_clock::now() - started).count();
}

/// Microseconds for one run (the best of the repeats), and the time relative to the reference (the median).
// cup: allow-plain the clock around a run cannot be a step of it
inline codeupipe::Value::Map measure(const codeupipe::Pipeline& pipeline, const codeupipe::Payload& input) {
    const auto work = [&] {
        const codeupipe::Payload out = pipeline.run(input);
        kept = out.to_dict().size();
    };
    seconds(reference);
    seconds(work);
    double best = 1e9;
    std::array<double, repeats> ratios{};
    for (double& ratio : ratios) {
        const double baseline = seconds(reference), elapsed = seconds(work);
        ratio = elapsed / baseline;
        best = std::min(best, elapsed);
    }
    std::ranges::sort(ratios);
    return {{"us_per_run", best / runs * 1e6},
            {"relative", ratios[repeats / 2]},
            {"output", pipeline.run(input).to_dict()}};
}

}  // namespace bench
