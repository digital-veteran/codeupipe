// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <charconv>
#include <cstdint>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>

#include "codeupipe/value.hpp"

namespace cup_syntax {

/// Reads JSON as a codeupipe::Value. C++ has no JSON reader of its own.
/// It throws std::invalid_argument, with the place, for text that is not JSON.
class JsonReader {
 public:
    using Value = codeupipe::Value;

    static Value read(std::string_view text) {
        JsonReader reader(text);
        Value value = reader.value(0);
        reader.space();
        if (reader.at_ != text.size()) reader.fail("text after the value");
        return value;
    }

 private:
    explicit JsonReader(std::string_view text) : text_(text) {}

    [[noreturn]] void fail(const std::string& what) const {
        throw std::invalid_argument("not JSON at offset " + std::to_string(at_) + ": " + what);
    }
    void space() {
        while (at_ < text_.size() && std::string_view(" \t\r\n").find(text_[at_]) != std::string_view::npos)
            ++at_;
    }
    bool take(char c) {
        space();
        if (at_ >= text_.size() || text_[at_] != c) return false;
        ++at_;
        return true;
    }
    void need(char c) {
        if (!take(c)) fail(std::string("no '") + c + "'");
    }
    bool word(std::string_view word) {
        if (!text_.substr(at_).starts_with(word)) return false;
        at_ += word.size();
        return true;
    }

    Value value(int depth) {
        if (depth > 200) fail("too deep");
        space();
        if (at_ >= text_.size()) fail("no value");
        const char c = text_[at_];
        if (c == '"') return string();
        if (c == '[') return list(depth);
        if (c == '{') return map(depth);
        if (word("null")) return nullptr;
        if (word("true")) return true;
        if (word("false")) return false;
        return number();
    }

    Value number() {
        double number = 0;
        const char* start = text_.data() + at_;
        const auto [end, error] = std::from_chars(start, text_.data() + text_.size(), number);
        if (error != std::errc()) fail("no value");
        // from_chars also reads "inf", "01" and "1.", which are not JSON.
        const std::string_view digits(start + (*start == '-' ? 1 : 0), end);
        const auto is_digit = [&](std::size_t at) {
            return at < digits.size() && digits[at] >= '0' && digits[at] <= '9';
        };
        const std::size_t dot = digits.find('.');
        if (!is_digit(0) || (digits[0] == '0' && is_digit(1)) ||
            (dot != std::string_view::npos && !is_digit(dot + 1))) {
            fail("no value");
        }
        at_ += static_cast<std::size_t>(end - start);
        return number;
    }

    Value list(int depth) {
        Value::List items;
        need('[');
        if (take(']')) return items;
        do {
            items.push_back(value(depth + 1));
        } while (take(','));
        need(']');
        return items;
    }

    Value map(int depth) {
        Value::Map items;
        need('{');
        if (take('}')) return items;
        do {
            space();
            std::string key = string();
            need(':');
            items.insert_or_assign(std::move(key), value(depth + 1));
        } while (take(','));
        need('}');
        return items;
    }

    std::string string() {
        need('"');
        std::string out;
        while (true) {
            if (at_ >= text_.size()) fail("a string with no end");
            const char c = text_[at_++];
            if (c == '"') return out;
            if (c != '\\') {
                out += c;
                continue;
            }
            if (at_ >= text_.size()) fail("a string with no end");
            const char escape = text_[at_++];
            constexpr std::string_view from = "\"\\/bfnrt", to = "\"\\/\b\f\n\r\t";
            if (const auto found = from.find(escape); found != std::string_view::npos) {
                out += to[found];
            } else if (escape == 'u') {
                std::uint32_t code = hex();
                if (code >= 0xD800 && code < 0xE000) {  // the first half of a pair, which needs its second
                    const std::uint32_t second = code < 0xDC00 && word("\\u") ? hex() : 0;
                    if (second < 0xDC00 || second >= 0xE000) fail("a half of a \\u pair");
                    code = 0x10000 + ((code - 0xD800) << 10) + (second - 0xDC00);
                }
                utf8(out, code);
            } else {
                fail("an unknown escape");
            }
        }
    }

    std::uint32_t hex() {
        std::uint32_t code = 0;
        const char* start = text_.data() + at_;
        if (at_ + 4 > text_.size() || std::from_chars(start, start + 4, code, 16).ptr != start + 4) {
            fail("a wrong \\u escape");
        }
        at_ += 4;
        return code;
    }

    static void utf8(std::string& out, std::uint32_t code) {
        const auto tail = [&](int shift) { out += static_cast<char>(0x80 | ((code >> shift) & 0x3F)); };
        if (code < 0x80) {
            out += static_cast<char>(code);
        } else if (code < 0x800) {
            out += static_cast<char>(0xC0 | (code >> 6));
            tail(0);
        } else if (code < 0x10000) {
            out += static_cast<char>(0xE0 | (code >> 12));
            tail(6);
            tail(0);
        } else {
            out += static_cast<char>(0xF0 | (code >> 18));
            tail(12);
            tail(6);
            tail(0);
        }
    }

    std::string_view text_;
    std::size_t at_ = 0;
};

}  // namespace cup_syntax
