// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/payload.hpp"

#include "check.hpp"

using codeupipe::Payload;
using codeupipe::Value;

TEST(the_map_that_the_caller_gives_is_copied) {
    const Value::Map data{{"a", 1}};
    Payload payload(data);
    payload.insert("b", 2);
    CHECK_EQ(data.size(), 1U);
}

TEST(an_absent_key_reads_as_null_and_has_tells_it_from_a_null_value) {
    const Payload payload{{"there", nullptr}, {"n", 1}};
    CHECK(payload.get("there").is_null() && payload.has("there"));
    CHECK(payload.get("absent").is_null() && !payload.has("absent"));
}

TEST(a_default_is_for_an_absent_key_only) {
    const Payload payload{{"there", nullptr}, {"n", 1}};
    CHECK_EQ(payload.get("absent", 5), Value(5));
    CHECK_EQ(payload.get("there", 5), Value());
}

TEST(a_write_changes_the_payload_and_gives_it_back) {
    Payload payload{{"a", 1}, {"b", 2}};
    Payload& same = payload.insert("a", 3).remove("b").remove("absent").with_trace("t-1");
    CHECK_EQ(&same, &payload);
    CHECK_EQ(payload.to_dict(), Value::Map{{"a", 3}});
    CHECK_EQ(payload.trace_id(), std::string("t-1"));
}

TEST(merge_the_other_side_wins) {
    Payload payload{{"a", 1}, {"b", 1}};
    payload.merge({{"a", 2}, {"c", 3}});
    CHECK_EQ(payload.to_dict(), Value::Map{{"a", 2}, {"b", 1}, {"c", 3}});
}

TEST(a_copy_is_separate) {
    const Payload payload{{"a", 1}, {"b", 2}};
    Payload copied = payload.copy();
    copied.insert("a", 9);
    CHECK_EQ(payload.get("a"), Value(1));
}

int main() { return check::run(); }
