// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// A pipeline that carries a type of the user in place of a Payload.
#include "check.hpp"
#include "codeupipe/codeupipe.hpp"

struct Order {
    double price = 0;
    bool bulk = false;
    Order copy() const { return *this; }
};

struct BulkPredicate : codeupipe::PredicateOf<Order> {
    bool test(const Order& order) const override { return order.price >= 100; }
};
struct MarkBulkFilter : codeupipe::FilterOf<Order> {
    void call(Order& order) const override { order.bulk = true; }
};
struct ReadTap : codeupipe::TapOf<Order> {
    void observe(const Order&) const override {}
};

TEST(a_pipeline_carries_a_type_of_your_own) {
    codeupipe::PipelineOf<Order> pipeline;
    pipeline.add_valve(BulkPredicate(), MarkBulkFilter());
    pipeline.add_tap(ReadTap());
    pipeline.observe(false, true);  // Order keeps no lineage, so this does nothing
    const Order input{.price = 100};
    CHECK(pipeline.run(input).bulk);
    CHECK(!input.bulk);
    CHECK(!pipeline.run({.price = 1}).bulk);
    CHECK_EQ(pipeline.state().executed(), std::vector<std::string>{"ReadTap"});
}

int main() { return check::run(); }
