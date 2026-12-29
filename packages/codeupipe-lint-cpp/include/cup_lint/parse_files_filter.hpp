// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cctype>
#include <fstream>
#include <iterator>
#include <memory>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/rules.hpp"
#include "cup_syntax/scanner.hpp"
#include "cup_syntax/tokenizer.hpp"

namespace cup_lint {

/// Reads each file: its tokens, its declarations and its markers. A file with a syntax error is a finding,
/// CUP-I000.
///
/// Reads files. Writes sources, findings, and errors for a file that cannot be read.
struct ParseFilesFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const std::string& path : run.files) {
            std::ifstream file(path, std::ios::binary);
            if (!file) {
                run.errors.push_back(path + ": cannot be read");
                continue;
            }
            try {
                auto source = std::make_shared<LintSource>();
                source->code = cup_syntax::Tokenizer::read(path, {std::istreambuf_iterator<char>(file), {}});
                source->declarations = cup_syntax::Scanner(source->code).file();
                source->markers = markers_of(source->code);
                run.sources.push_back(std::move(source));
            } catch (const cup_syntax::SyntaxError& error) {
                run.findings.push_back(make_finding(path, error.line, error.col, "CUP-I000",
                                                    "The file does not parse: " + std::string(error.what())));
            }
        }
    }

 private:
    // Each line of a comment that starts with "cup: allow-...". Text in a string is not a comment.
    static std::vector<Marker> markers_of(const cup_syntax::Source& source) {
        std::vector<Marker> found;
        for (const cup_syntax::Comment& comment : source.comments) {
            int line = comment.line;
            std::string_view rest = comment.text;
            while (!rest.empty()) {
                const std::size_t end = rest.find('\n');
                const std::string_view piece = rest.substr(0, end);
                const bool first = line == comment.line;
                const std::size_t lead = lead_of(piece);
                if (std::string kind = kind_of(piece.substr(lead)); !kind.empty()) {
                    const int col = static_cast<int>(lead) + (first ? comment.col : 1);
                    found.push_back({line, col, std::move(kind), !first || comment.alone});
                }
                rest = end == std::string_view::npos ? "" : rest.substr(end + 1);
                ++line;
            }
        }
        return found;
    }

    // The size of the space and the comment characters at the start: "//", "///", "/*", or "*" of a line
    // inside.
    static std::size_t lead_of(std::string_view piece) {
        std::size_t at = piece.find_first_not_of(" \t");
        if (at == std::string_view::npos) return piece.size();
        at = piece.find_first_not_of(piece.substr(at).starts_with("*/") ? "" : "/*!", at);
        at = at == std::string_view::npos ? piece.size() : piece.find_first_not_of(" \t", at);
        return at == std::string_view::npos ? piece.size() : at;
    }

    // "allow-plain" for "cup: allow-plain the reason", and "" for text that is not a marker.
    static std::string kind_of(std::string_view text) {
        if (!text.starts_with("cup:")) return "";
        text.remove_prefix(4);
        while (text.starts_with(" ") || text.starts_with("\t")) text.remove_prefix(1);
        if (!text.starts_with("allow-")) return "";
        std::size_t end = 0;
        while (end < text.size() && (std::isalnum(static_cast<unsigned char>(text[end])) || text[end] == '-'))
            ++end;
        return std::string(text.substr(0, end));
    }
};

}  // namespace cup_lint
