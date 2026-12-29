// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/key_predicate.hpp"

#include "check.hpp"

using codeupipe::KeyPredicate;
using codeupipe::KeyType;
using codeupipe::Payload;
using codeupipe::Value;

TEST(each_type_is_true_for_its_own_value_only) {
    const Payload payload{{"null", nullptr}, {"boolean", true},       {"number", 1},
                          {"string", "a"},   {"list", Value::List{}}, {"map", Value::Map{}}};
    const std::vector<std::pair<const char*, KeyType>> types{
        {"null", KeyType::null},     {"boolean", KeyType::boolean}, {"number", KeyType::number},
        {"string", KeyType::string}, {"list", KeyType::list},       {"map", KeyType::map}};
    for (const auto& [key, key_type] : types) {
        for (const auto& [other, type] : types) {
            CHECK_EQ(KeyPredicate(key, type).test(payload), std::string(key) == other);
        }
        CHECK(KeyPredicate(key).test(payload));
    }
}

TEST(an_absent_key_is_false_for_null_too) {
    CHECK(!KeyPredicate("k", KeyType::null).test({}));
    CHECK(!KeyPredicate("k").test({}));
}

int main() { return check::run(); }
