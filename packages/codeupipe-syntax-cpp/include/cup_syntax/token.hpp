// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cstddef>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace cup_syntax {

enum class Kind { word, number, string, character, symbol, end };

/// A token of C++. text is a part of the text of its Source.
struct Token {
    Kind kind = Kind::end;
    std::string_view text;
    std::size_t offset = 0;
    int line = 0;
    int col = 0;

    bool is(std::string_view wanted) const { return text == wanted && kind != Kind::string; }
    bool is_word() const { return kind == Kind::word; }
    std::size_t end() const { return offset + text.size(); }
};

struct Comment {
    std::string_view text;
    int line = 0;
    int col = 0;
    /// There is no code before it on its line.
    bool alone = false;
};

/// "#include <cmath>" has the path "<cmath>".
struct Include {
    std::string path;
    int line = 0;
};

struct SyntaxError : std::runtime_error {
    SyntaxError(const std::string& message, int line_, int col_)
        : std::runtime_error(message), line(line_), col(col_) {}
    int line;
    int col;
};

/// A file, as tokens. The last token is of the kind end.
struct Source {
    std::string path;
    std::shared_ptr<const std::string> text;
    std::vector<Token> tokens;
    /// The index of the token that closes the bracket at an index, and the other way round.
    std::map<std::size_t, std::size_t> pairs;
    std::vector<Comment> comments;
    std::vector<Include> includes;

    const Token& at(std::size_t index) const {
        return tokens[index < tokens.size() ? index : tokens.size() - 1];
    }
    std::string_view slice(std::size_t from, std::size_t to) const {
        return std::string_view(*text).substr(from, to - from);
    }
};

/// The tokens from first up to and without last.
struct Range {
    std::size_t first = 0;
    std::size_t last = 0;

    bool empty() const { return first >= last; }
    bool has(std::size_t index) const { return index >= first && index < last; }
};

/// The code of a range, as it is in the file.
inline std::string code_of(const Source& source, Range range) {
    if (range.empty()) return "";
    return std::string(source.slice(source.at(range.first).offset, source.at(range.last - 1).end()));
}

/// The code of a range in one line, with each run of white space made to one space.
inline std::string line_of(const Source& source, Range range) {
    std::string out;
    std::size_t end = 0;
    for (std::size_t i = range.first; i < range.last; ++i) {
        const Token& token = source.at(i);
        if (i > range.first && token.offset > end) out += ' ';
        out += token.text;
        end = token.end();
    }
    return out;
}

}  // namespace cup_syntax
