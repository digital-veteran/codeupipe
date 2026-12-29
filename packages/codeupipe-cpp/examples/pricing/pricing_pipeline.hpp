// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "at_least_predicate.hpp"
#include "audit_tap.hpp"
#include "codeupipe/codeupipe.hpp"
#include "discount_filter.hpp"
#include "mark_bulk_filter.hpp"

class PricingPipeline : public codeupipe::Pipeline {
 public:
    PricingPipeline() {
        add_filter(DiscountFilter(0.1));
        // MarkBulkFilter runs only when the predicate is true.
        add_valve(AtLeastPredicate("qty", 10), MarkBulkFilter());
        // A Tap only reads. If it fails, State records the error and the run goes on.
        add_tap(AuditTap());
    }
};
