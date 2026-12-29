// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/value.hpp"

#include <cstdint>
#include <limits>
#include <sstream>
#include <type_traits>

#include "check.hpp"

using codeupipe::Value;

static std::string text(const Value& value) {
    std::ostringstream out;
    out << value;
    return out.str();
}

TEST(each_shape_of_json_is_a_value) {
    CHECK(Value().is_null() && Value(nullptr).is_null());
    CHECK(Value(true).is_bool() && !Value(true).is_number());
    CHECK(Value("text").is_string() && !Value("text").is_bool());
    CHECK(Value(Value::List{1, "a"}).is_list());
    CHECK(Value(Value::Map{{"a", 1}}).is_map());
}

TEST(each_number_of_cpp_is_a_double) {
    CHECK_EQ(Value(12).as_number(), 12.0);
    CHECK_EQ(Value(std::int64_t{12}), Value(12.0));
    CHECK_EQ(Value(12U), Value(12.0F));
}

TEST(one_is_not_true) { CHECK(!(Value(1) == Value(true))); }

TEST(a_pointer_and_a_character_are_not_values) {
    static_assert(!std::is_constructible_v<Value, int*>);
    static_assert(!std::is_constructible_v<Value, char>);
}

TEST(an_or_read_gives_the_fallback_for_another_type) {
    CHECK_EQ(Value("x").number_or(3), 3.0);
    CHECK_EQ(Value(1).string_or("none"), std::string("none"));
    CHECK_EQ(Value().bool_or(true), true);
    CHECK_EQ(Value(false).bool_or(true), false);
}

TEST(an_as_read_of_another_type_says_what_it_is) {
    CHECK_THROWS(std::invalid_argument, "is not a number, it is string", (void)Value("x").as_number());
}

TEST(a_value_is_written_as_json) {
    CHECK_EQ(
        text(Value::Map{{"b", Value::List{1, 2.5, nullptr}}, {"a", "say \"hi\"\n"}, {"c", Value::Map{}}}),
        R"({"a": "say \"hi\"\u000a", "b": [1, 2.5, null], "c": {}})");
    CHECK_EQ(text(Value::List{}), "[]");
    CHECK_EQ(text(std::numeric_limits<double>::infinity()), "null");
}

int main() { return check::run(); }
