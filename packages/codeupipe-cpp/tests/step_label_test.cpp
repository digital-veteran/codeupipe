// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/step_label.hpp"

#include "check.hpp"

using codeupipe::label_in;
using codeupipe::label_of;

namespace shop {
struct Inner {};
template <class T>
struct Wrapper {
    struct Part {};
};
}  // namespace shop

TEST(the_label_is_the_name_of_the_type_alone) {
    CHECK_EQ(label_of(typeid(shop::Inner)), std::string("Inner"));
    CHECK_EQ(label_of(typeid(shop::Wrapper<shop::Inner>)), std::string("Wrapper"));
    CHECK_EQ(label_of(typeid(shop::Wrapper<shop::Inner>::Part)), std::string("Part"));
}

TEST(a_type_with_no_name_is_anonymous) {
    const auto lambda = [] {};
    const struct {
    } unnamed;
    CHECK_EQ(label_of(typeid(lambda)), std::string("anonymous"));
    CHECK_EQ(label_of(typeid(unnamed)), std::string("anonymous"));
}

TEST(the_names_that_each_compiler_writes) {
    CHECK_EQ(label_in("(anonymous namespace)::DiscountFilter"), std::string("DiscountFilter"));
    CHECK_EQ(label_in("class shop::Wrapper<struct shop::Inner>"), std::string("Wrapper"));
    CHECK_EQ(label_in("struct main::__l2::Step"), std::string("Step"));
    CHECK_EQ(label_in("main::{lambda()#1}"), std::string("anonymous"));
    CHECK_EQ(label_in("class <lambda_1>"), std::string("anonymous"));
}

int main() { return check::run(); }
