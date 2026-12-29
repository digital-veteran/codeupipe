// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cctype>
#include <filesystem>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/primitives.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds a primitive whose class name or file name does not fit: CUP-I006, I007. A file of tests is not
/// checked.
///
/// CUP-I007: the class name ends with its role, such as Filter.
/// CUP-I006: the file name is the class name in snake_case, then ".hpp" or another ending of C++.
///
/// Reads sources. Writes findings.
struct AnalyzePrimitiveNamesFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            const std::filesystem::path path(source->code.path);
            if (is_test_file(source->code.path)) continue;
            for (const Primitive& primitive : primitives_in(*source)) {
                const std::string& name = primitive.type->name;
                std::string wanted = name;
                if (!wanted.ends_with(primitive.role)) {
                    wanted += primitive.role;
                    run.findings.push_back(make_finding(*source, primitive.type->name_at, "CUP-I007",
                                                        primitive.role + " `" + name +
                                                            "` does not say what it is. Name it `" + wanted +
                                                            "`"));
                }
                if (const std::string snake = snake_case(wanted); path.stem().string() != snake) {
                    run.findings.push_back(make_finding(*source, primitive.type->name_at, "CUP-I006",
                                                        "`" + wanted + "` is in `" +
                                                            path.filename().string() + "`. Put it in `" +
                                                            snake + path.extension().string() + "`"));
                }
            }
        }
    }

    /// "DiscountFilter" gives "discount_filter", "HTTPGetFilter" gives "http_get_filter" and "V2Filter" gives
    /// "v2_filter".
    static std::string snake_case(const std::string& name) {
        const auto upper = [&](std::size_t at) {
            return at < name.size() && name[at] >= 'A' && name[at] <= 'Z';
        };
        const auto lower = [&](std::size_t at) {
            return at < name.size() && name[at] >= 'a' && name[at] <= 'z';
        };
        std::string out;
        for (std::size_t i = 0; i < name.size(); ++i) {
            const bool starts = i > 0 && upper(i) && name[i - 1] != '_' && (!upper(i - 1) || lower(i + 1));
            if (starts) out += '_';
            out += static_cast<char>(std::tolower(static_cast<unsigned char>(name[i])));
        }
        return out;
    }
};

}  // namespace cup_lint
