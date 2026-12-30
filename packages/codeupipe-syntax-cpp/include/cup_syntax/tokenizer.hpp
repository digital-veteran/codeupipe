// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <array>
#include <cctype>
#include <memory>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "cup_syntax/token.hpp"

namespace cup_syntax {

/// Makes the tokens of a C++ file, and pairs its brackets.
///
/// It knows comments, strings (raw strings too), characters and numbers. A line of the preprocessor gives no
/// tokens. Of an #if with an #else, the first branch gives tokens and the others do not, but for "#if 0". It
/// throws SyntaxError for a string, a comment or a bracket that has no end.
class Tokenizer {
 public:
    static Source read(std::string path, std::string text) {
        Source source;
        source.path = std::move(path);
        source.text = std::make_shared<const std::string>(std::move(text));
        Tokenizer(source).run();
        return source;
    }

 private:
    explicit Tokenizer(Source& source) : source_(source), text_(*source.text) {}

    static bool starts_word(char c) {
        return std::isalpha(static_cast<unsigned char>(c)) || c == '_' || c == '$' || (c & 0x80) != 0;
    }
    static bool in_word(char c) { return starts_word(c) || std::isdigit(static_cast<unsigned char>(c)); }

    char peek(std::size_t ahead = 0) const { return at_ + ahead < text_.size() ? text_[at_ + ahead] : '\0'; }

    void step() {
        if (text_[at_] == '\n') {
            ++line_;
            line_start_ = at_ + 1;
            code_on_line_ = false;
        }
        ++at_;
    }
    void to(std::size_t end) {
        while (at_ < end) step();
    }
    int col(std::size_t offset) const { return static_cast<int>(offset - line_start_) + 1; }

    void run() {
        if (text_.starts_with("\xEF\xBB\xBF")) at_ = line_start_ = 3;
        while (at_ < text_.size()) {
            const char c = peek();
            if (std::isspace(static_cast<unsigned char>(c)) ||
                (c == '\\' && (peek(1) == '\n' || peek(1) == '\r'))) {
                step();
            } else if (c == '/' && (peek(1) == '/' || peek(1) == '*')) {
                comment();
            } else if (c == '#' && !code_on_line_) {
                directive();
            } else {
                token();
            }
        }
        source_.tokens.push_back({Kind::end, {}, text_.size(), line_, col(at_)});
        pair();
    }

    void comment() {
        const int line = line_, column = col(at_);
        const bool alone = !code_on_line_;
        const std::size_t start = at_;
        std::size_t end = 0;
        if (peek(1) == '/') {
            end = std::min(text_.find('\n', at_), text_.size());
        } else {
            end = text_.find("*/", at_ + 2);
            if (end == std::string_view::npos) throw SyntaxError("a comment has no end", line, column);
            end += 2;
        }
        if (reads()) source_.comments.push_back({text_.substr(start, end - start), line, column, alone});
        to(end);
        code_on_line_ = code_on_line_ || !alone;
    }

    // The end of a line. A backslash carries it on.
    std::size_t end_of_line() const {
        std::size_t end = at_;
        while (end < text_.size() && text_[end] != '\n') end = after_character(end);
        return std::min(end, text_.size());
    }

    // The end of the code of a line of the preprocessor: a "//" comment after it can be a marker.
    std::size_t end_of_directive() const {
        std::size_t end = at_;
        char quote = '\0';
        while (end < text_.size() && text_[end] != '\n') {
            const std::string_view rest = text_.substr(end);
            if (quote == '\0' && rest.starts_with("//")) break;
            if (quote == '\0' && rest.starts_with("/*")) {
                end = std::min(text_.find("*/", end + 2), text_.size() - 2) + 2;
                continue;
            }
            if (text_[end] == '"') quote = quote == '\0' ? '"' : '\0';
            end = after_character(end);
        }
        return std::min(end, text_.size());
    }

    // With a backslash, the character after it too.
    std::size_t after_character(std::size_t at) const {
        if (text_[at] != '\\') return at + 1;
        return at + (text_.substr(at + 1).starts_with("\r\n") ? 3 : 2);
    }

    void directive() {
        const std::size_t end_of_code = end_of_directive();
        const std::string_view line = text_.substr(at_, end_of_code - at_);
        std::string_view rest = line.substr(1);
        const auto trim = [&rest] {
            while (!rest.empty() && (rest.front() == ' ' || rest.front() == '\t')) rest.remove_prefix(1);
        };
        trim();
        std::size_t size = 0;
        while (size < rest.size() && in_word(rest[size])) ++size;
        const std::string_view name = rest.substr(0, size);
        rest.remove_prefix(size);
        trim();
        if (name == "if" || name == "ifdef" || name == "ifndef") {
            const bool off =
                name == "if" && (rest.starts_with("0") && (rest.size() == 1 || !in_word(rest[1])));
            branches_.push_back({!off, !off});
        } else if ((name == "else" || name.starts_with("elif")) && !branches_.empty()) {
            branches_.back().reads = !branches_.back().taken;
            branches_.back().taken = true;
        } else if (name == "endif" && !branches_.empty()) {
            branches_.pop_back();
        } else if (name == "include" && reads() && !rest.empty()) {
            const std::size_t end = rest.find(rest.front() == '<' ? '>' : '"', 1);
            if (end != std::string_view::npos) {
                source_.includes.push_back({std::string(rest.substr(0, end + 1)), line_});
            }
        }
        to(end_of_code);
        code_on_line_ = peek() == '/';
    }

    bool reads() const {
        for (const Branch& branch : branches_) {
            if (!branch.reads) return false;
        }
        return true;
    }

    void token() {
        const std::size_t start = at_;
        const int line = line_, column = col(at_);
        Kind kind = Kind::symbol;
        std::size_t end = start + 1;
        const char c = peek();
        if (starts_word(c)) {
            while (end < text_.size() && in_word(text_[end])) ++end;
            kind = Kind::word;
            const std::string_view word = text_.substr(start, end - start);
            const char next = end < text_.size() ? text_[end] : '\0';
            if (next == '"' &&
                (word == "R" || word == "u8R" || word == "uR" || word == "UR" || word == "LR")) {
                kind = Kind::string;
                end = raw_string(end, line, column);
            } else if ((next == '"' || next == '\'') &&
                       (word == "u8" || word == "u" || word == "U" || word == "L")) {
                kind = next == '"' ? Kind::string : Kind::character;
                end = quoted(end, line, column);
            }
        } else if (std::isdigit(static_cast<unsigned char>(c)) ||
                   (c == '.' && std::isdigit(static_cast<unsigned char>(peek(1))))) {
            kind = Kind::number;
            while (end < text_.size()) {
                const char n = text_[end], before = text_[end - 1];
                const bool sign = (n == '+' || n == '-') &&
                                  (before == 'e' || before == 'E' || before == 'p' || before == 'P') &&
                                  !(text_.substr(start, 2) == "0x" && (before == 'e' || before == 'E'));
                const bool separator = n == '\'' && end + 1 < text_.size() && in_word(text_[end + 1]);
                if (!in_word(n) && n != '.' && !sign && !separator) break;
                ++end;
            }
        } else if (c == '"' || c == '\'') {
            kind = c == '"' ? Kind::string : Kind::character;
            end = quoted(start, line, column);
        } else {
            // ">>" can close two template lists, so it is two tokens.
            constexpr std::array<std::string_view, 24> symbols{
                "<=>", "<<=", "...", "->*", "::", "->", "==", "!=", "<=", ">=", "&&", "||",
                "++",  "--",  "+=",  "-=",  "*=", "/=", "%=", "&=", "|=", "^=", "<<", ".*"};
            for (std::string_view symbol : symbols) {
                if (text_.substr(start).starts_with(symbol)) {
                    end = start + symbol.size();
                    break;
                }
            }
        }
        if (reads()) source_.tokens.push_back({kind, text_.substr(start, end - start), start, line, column});
        to(end);
        code_on_line_ = true;
    }

    std::size_t quoted(std::size_t open, int line, int column) const {
        const char quote = text_[open];
        for (std::size_t at = open + 1; at < text_.size() && text_[at] != '\n'; at = after_character(at)) {
            if (text_[at] == quote) return at + 1;
        }
        if (!reads()) return end_of_line();
        throw SyntaxError(quote == '"' ? "a string has no end" : "a character has no end", line, column);
    }

    std::size_t raw_string(std::size_t open, int line, int column) const {
        const std::size_t bracket = text_.find('(', open);
        if (bracket != std::string_view::npos) {
            const std::string close = ")" + std::string(text_.substr(open + 1, bracket - open - 1)) + "\"";
            const std::size_t end = text_.find(close, bracket);
            if (end != std::string_view::npos) return end + close.size();
        }
        throw SyntaxError("a string has no end", line, column);
    }

    void pair() {
        std::vector<std::size_t> open;
        for (std::size_t i = 0; i < source_.tokens.size(); ++i) {
            const Token& token = source_.tokens[i];
            if (token.kind != Kind::symbol) continue;
            if (token.is("(") || token.is("[") || token.is("{")) {
                open.push_back(i);
            } else if (token.is(")") || token.is("]") || token.is("}")) {
                const std::string_view wanted = token.is(")") ? "(" : token.is("]") ? "[" : "{";
                if (open.empty() || !source_.tokens[open.back()].is(wanted)) {
                    throw SyntaxError("'" + std::string(token.text) + "' closes nothing", token.line,
                                      token.col);
                }
                source_.pairs[open.back()] = i;
                source_.pairs[i] = open.back();
                open.pop_back();
            }
        }
        if (!open.empty()) {
            const Token& token = source_.tokens[open.back()];
            throw SyntaxError("'" + std::string(token.text) + "' is not closed", token.line, token.col);
        }
    }

    struct Branch {
        bool reads;
        bool taken;
    };

    Source& source_;
    std::string_view text_;
    std::size_t at_ = 0;
    std::size_t line_start_ = 0;
    int line_ = 1;
    bool code_on_line_ = false;
    std::vector<Branch> branches_;
};

}  // namespace cup_syntax
