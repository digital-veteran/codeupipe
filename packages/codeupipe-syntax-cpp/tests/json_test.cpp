// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "cup_syntax/json.hpp"

#include <stdexcept>

#include "check.hpp"

using codeupipe::Value;
using cup_syntax::JsonReader;

TEST(each_shape_is_read) {
    const Value value = JsonReader::read(R"( {"a": [1, -2.5e1, true, null, "x"], "b": {}, "c": []} )");
    const Value::List list{1, -25, true, nullptr, "x"};
    CHECK_EQ(value, Value(Value::Map{{"a", list}, {"b", Value::Map{}}, {"c", Value::List{}}}));
}

TEST(escapes_are_read) {
    CHECK_EQ(JsonReader::read(R"("a\n\"\\\u0041\u00e9\u20ac\ud83d\ude00")"),
             Value("a\n\"\\A\u00e9\u20ac\U0001F600"));
}

TEST(what_is_not_json_is_refused) {
    for (const char* text :
         {"", "{", "[1,]", "{\"a\" 1}", "nul", "1 2", "\"a", "\"\\x\"", "\"\\u12\"", "inf", "nan"}) {
        CHECK_THROWS(std::invalid_argument, "not JSON", JsonReader::read(text));
    }
}

int main() { return check::run(); }
