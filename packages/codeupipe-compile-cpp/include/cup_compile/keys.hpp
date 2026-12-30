// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cctype>
#include <set>
#include <string>
#include <string_view>
#include <vector>

#include "cup_compile/refusal.hpp"

namespace cup_compile {

/// The type of a key of the data: that of each value that the steps write or read, when it is one type.
enum class KeyKind { number, boolean, string, any };

struct Key {
    std::string name;
    std::string field;
    std::set<KeyKind> seen;

    /// A key that is only tested or removed is any, too.
    KeyKind kind() const { return seen.size() == 1 ? *seen.begin() : KeyKind::any; }
    bool typed() const { return kind() != KeyKind::any; }

    /// The type of the field.
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    std::string type() const {
        switch (kind()) {
            case KeyKind::number:
                return "double";
            case KeyKind::boolean:
                return "bool";
            case KeyKind::string:
                return "std::string";
            case KeyKind::any:
                break;
        }
        return "Value";
    }
};

/// The keys of the data, in the order in which the steps name them.
class Keys {
 public:
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    Key& at(const std::string& name) {
        for (Key& key : keys_) {
            if (key.name == name) return key;
        }
        keys_.push_back({name, field_of(name), {}});
        return keys_.back();
    }
    const std::vector<Key>& all() const { return keys_; }

 private:
    // A key can be any text, and a field is a name of C++.
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    std::string field_of(const std::string& name) const {
        static const std::set<std::string_view> words{
            "alignas", "alignof", "and", "asm", "auto", "bool", "break", "case", "catch", "char", "class",
            "concept", "const", "continue", "co_await", "default", "delete", "do", "double", "else", "enum",
            "explicit", "export", "extern", "false", "float", "for", "friend", "goto", "if", "inline", "int",
            "long", "module", "mutable", "namespace", "new", "noexcept", "not", "nullptr", "operator", "or",
            "private", "protected", "public", "register", "requires", "return", "short", "signed", "sizeof",
            "static", "struct", "switch", "template", "this", "throw", "true", "try", "typedef", "typeid",
            "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "while", "xor", "import",
            "wchar_t", "and_eq", "bitand", "bitor", "char8_t", "char16_t", "char32_t", "compl", "const_cast",
            "consteval", "constexpr", "constinit", "co_return", "co_yield", "decltype", "dynamic_cast",
            "not_eq", "or_eq", "reinterpret_cast", "static_assert", "static_cast", "thread_local", "xor_eq",
            // A type of the module, and macros of the standard library.
            "Value", "NULL", "EOF", "errno"};
        std::string out;
        for (const char c : name) {
            const bool plain = (c & 0x80) == 0 && (std::isalnum(static_cast<unsigned char>(c)) || c == '_');
            out += plain ? c : '_';
        }
        if (out.empty() || std::isdigit(static_cast<unsigned char>(out[0])) || out.starts_with("cup_") ||
            out[0] == '_') {
            out = "key_" + out;
        }
        if (words.contains(out)) out += "_";
        const auto used = [&](const std::string& field) {
            for (const Key& key : keys_) {
                if (key.field == field) return true;
            }
            return false;
        };
        if (!used(out)) return out;
        int count = 2;
        while (used(out + "_" + std::to_string(count))) ++count;
        return out + "_" + std::to_string(count);
    }

    std::vector<Key> keys_;
};

}  // namespace cup_compile
