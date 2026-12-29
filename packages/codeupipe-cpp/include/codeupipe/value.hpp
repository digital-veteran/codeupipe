// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <charconv>
#include <cmath>
#include <concepts>
#include <cstddef>
#include <functional>
#include <map>
#include <ostream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

namespace codeupipe {

/// A number of C++ that a Value keeps as a double. A bool and a character are not numbers.
template <class N>
concept Number = std::is_arithmetic_v<N> && !std::same_as<N, bool> && !std::same_as<N, char> &&
                 !std::same_as<N, wchar_t> && !std::same_as<N, char8_t> && !std::same_as<N, char16_t> &&
                 !std::same_as<N, char32_t>;

/// A value of a Payload, in the shapes of JSON: null, a bool, a number, a string, a list or a map.
///
/// There is one number type, double, as JSON has. The keys of a map are in the order of their names.
///
///     Value price = 100;
///     price.number_or(0);   // 100, and 0 for a value that is not a number
///     price.as_number();    // 100, and throws std::invalid_argument for one that is not
class Value {
 public:
    using List = std::vector<Value>;
    using Map = std::map<std::string, Value, std::less<>>;

    Value() = default;
    Value(std::nullptr_t) {}
    template <std::same_as<bool> B>
    Value(B value) : held_(value) {}
    template <Number N>
    Value(N value) : held_(static_cast<double>(value)) {}
    Value(const char* value) : held_(std::string(value)) {}
    Value(std::string_view value) : held_(std::string(value)) {}
    Value(std::string value) : held_(std::move(value)) {}
    Value(List value) : held_(std::move(value)) {}
    Value(Map value) : held_(std::move(value)) {}
    /// Another pointer is not a value: without this, it would be a bool.
    template <class T>
    Value(T*) = delete;

    bool is_null() const { return std::holds_alternative<std::monostate>(held_); }
    bool is_bool() const { return std::holds_alternative<bool>(held_); }
    bool is_number() const { return std::holds_alternative<double>(held_); }
    bool is_string() const { return std::holds_alternative<std::string>(held_); }
    bool is_list() const { return std::holds_alternative<List>(held_); }
    bool is_map() const { return std::holds_alternative<Map>(held_); }

    bool as_bool() const { return as<bool>("a bool"); }
    double as_number() const { return as<double>("a number"); }
    const std::string& as_string() const { return as<std::string>("a string"); }
    const List& as_list() const { return as<List>("a list"); }
    const Map& as_map() const { return as<Map>("a map"); }

    bool bool_or(bool fallback) const { return is_bool() ? std::get<bool>(held_) : fallback; }
    double number_or(double fallback) const { return is_number() ? std::get<double>(held_) : fallback; }
    std::string string_or(std::string fallback) const {
        return is_string() ? std::get<std::string>(held_) : std::move(fallback);
    }

    /// The word for the type, as KeyPredicate and the errors have it.
    std::string_view type_name() const {
        constexpr std::string_view names[] = {"null", "bool", "number", "string", "list", "map"};
        return names[held_.index()];
    }

    /// Equal by content. A number is never equal to a bool: they are values of two types.
    friend bool operator==(const Value& a, const Value& b) { return a.held_ == b.held_; }

    /// Writes the value as JSON.
    friend std::ostream& operator<<(std::ostream& out, const Value& value) {
        value.write(out);
        return out;
    }

 private:
    template <class T>
    const T& as(const char* wanted) const {
        if (const T* found = std::get_if<T>(&held_)) return *found;
        throw std::invalid_argument("the value is not " + std::string(wanted) + ", it is " +
                                    std::string(type_name()));
    }

    static void write_text(std::ostream& out, std::string_view text) {
        constexpr char digits[] = "0123456789abcdef";
        out << '"';
        for (char c : text) {
            if (c == '"' || c == '\\') {
                out << '\\' << c;
            } else if (static_cast<unsigned char>(c) < 0x20) {
                out << "\\u00" << digits[c >> 4] << digits[c & 15];
            } else {
                out << c;
            }
        }
        out << '"';
    }

    void write(std::ostream& out) const {
        if (is_null()) {
            out << "null";
        } else if (is_bool()) {
            out << (std::get<bool>(held_) ? "true" : "false");
        } else if (is_number()) {
            char text[32];
            const double number = std::get<double>(held_);
            // JSON has no infinity and no NaN.
            if (!std::isfinite(number)) {
                out << "null";
                return;
            }
            out << std::string_view(text, std::to_chars(text, text + sizeof text, number).ptr - text);
        } else if (is_string()) {
            write_text(out, std::get<std::string>(held_));
        } else if (is_list()) {
            const char* before = "[";
            for (const Value& item : std::get<List>(held_)) {
                out << std::exchange(before, ", ") << item;
            }
            out << (*before == '[' ? "[]" : "]");
        } else {
            const char* before = "{";
            for (const auto& [key, item] : std::get<Map>(held_)) {
                out << std::exchange(before, ", ");
                write_text(out, key);
                out << ": " << item;
            }
            out << (*before == '{' ? "{}" : "}");
        }
    }

    std::variant<std::monostate, bool, double, std::string, List, Map> held_;
};

/// Writes a map, such as that of Payload::to_dict, as JSON.
inline std::ostream& operator<<(std::ostream& out, const Value::Map& map) { return out << Value(map); }

}  // namespace codeupipe
