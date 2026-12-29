// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Uses the Payload as a whole: to_dict, copy and merge.
#pragma once

#include <sstream>
#include <stdexcept>
#include <string>

#include "codeupipe/codeupipe.hpp"

/// Tries a change on a copy, keeps the copy as a map, and takes it for large totals.
struct DraftFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        codeupipe::Payload draft = payload.copy();
        const double total = draft.get("total").as_number();
        draft.insert("total", total * 2);
        draft.insert("owner", "draft");
        payload.insert("draft", draft.to_dict());
        if (total > 10) payload.merge(draft);
    }
};

struct StampFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override {
        const std::string owner = payload.get("owner").string_or("");
        payload.merge(codeupipe::Payload(
            {{"stamp", owner + "!"}, {"count", 1}, {"empty", nullptr}, {"owner", payload.get("draft")}}));
        payload.merge({{"stamp", "-" + payload.get("stamp").as_string()}});
        payload.merge(codeupipe::Payload({}));
    }
};

/// Writes text over a key that holds a number.
struct LabelFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override { payload.insert("count", "one"); }
};

/// Fails with the data in its message, so that a test can see it.
struct ReportTap : codeupipe::Tap {
    void observe(const codeupipe::Payload& payload) const override {
        auto seen = payload.copy();
        seen.remove("draft");
        std::ostringstream out;
        out << seen.to_dict();
        throw std::runtime_error(out.str());
    }
};

struct LedgerPipeline : codeupipe::Pipeline {
    LedgerPipeline() {
        add_filter(DraftFilter());
        add_filter(StampFilter());
        add_filter(LabelFilter());
        add_tap(ReportTap());
    }
};
