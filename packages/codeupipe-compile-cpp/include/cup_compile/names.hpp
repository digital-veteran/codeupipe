// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>

#include "cup_compile/compile_run.hpp"

namespace cup_compile {

/// "PricingData" for PricingPipeline: the struct of the module.
// cup: allow-plain shared by the Filters: the name of the struct
inline std::string data_name(const CompileRun& run) {
    std::string name = run.pipeline;
    if (name.ends_with("Pipeline")) name.resize(name.size() - 8);
    return name + "Data";
}

}  // namespace cup_compile
