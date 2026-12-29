// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <iostream>

#include "codeupipe/codeupipe.hpp"

/// A Tap: it reads the Payload and changes nothing. If it fails, State records the error and the run goes on.
struct AuditTap : codeupipe::Tap {
    void observe(const codeupipe::Payload& payload) const override {
        std::cout << "audit: " << payload.to_dict() << "\n";
    }
};
