// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>

#include "cup_syntax/json.hpp"
#include "cup_syntax/token.hpp"

namespace cup_compile {

/// The text of a string literal, or nothing for one with an escape that is not read here.
// cup: allow-plain shared by the Filters: it reads a literal
inline std::optional<std::string> text_of(const cup_syntax::Token& token) {
    if (token.kind != cup_syntax::Kind::string) return std::nullopt;
    std::string_view text = token.text;
    if (text.starts_with("R\"")) {
        const std::size_t open = text.find('('), size = open - 2;
        return std::string(text.substr(open + 1, text.size() - open - size - 3));
    }
    if (!text.starts_with("\"")) return std::nullopt;
    try {
        return cup_syntax::JsonReader::read(text).as_string();
    } catch (const std::invalid_argument&) {
        return std::nullopt;
    }
}

/// A text as a string literal of C++.
// cup: allow-plain shared by the Filters: it writes a literal
inline std::string literal_of(std::string_view text) {
    std::string out = "\"";
    for (const char c : text) {
        const auto byte = static_cast<unsigned char>(c);
        if (c == '"' || c == '\\') {
            out += '\\';
            out += c;
        } else if (c == '\n') {
            out += "\\n";
        } else if (byte < 32 || byte == 127) {
            // Three digits of an octal escape: a digit after it is not a part of it.
            out += '\\';
            for (const int shift : {6, 3, 0}) out += static_cast<char>('0' + ((byte >> shift) & 7));
        } else {
            out += c;
        }
    }
    return out + "\"";
}

}  // namespace cup_compile
