// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "../examples/pricing/pricing_pipeline.hpp"

#include "check.hpp"

using Labels = std::vector<std::string>;
using codeupipe::Value;

TEST(a_large_order_is_marked_as_bulk) {
    PricingPipeline pipeline;
    CHECK_EQ(pipeline.run({{"price", 100}, {"qty", 12}}).to_dict(),
             Value::Map{{"price", 90}, {"qty", 12}, {"bulk", true}});
    CHECK_EQ(pipeline.state().executed(), Labels{"DiscountFilter", "MarkBulkFilter", "AuditTap"});
}

TEST(a_small_order_gets_the_discount_only) {
    PricingPipeline pipeline;
    CHECK_EQ(pipeline.run({{"price", 100}, {"qty", 2}}).to_dict(), Value::Map{{"price", 90}, {"qty", 2}});
    CHECK_EQ(pipeline.state().skipped(), Labels{"MarkBulkFilter"});
}

int main() { return check::run(); }
