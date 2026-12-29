// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"
#include "cup_compile/compile_run.hpp"
#include "cup_compile/emit_module_filter.hpp"
#include "cup_compile/lower_steps_filter.hpp"
#include "cup_compile/read_sources_filter.hpp"
#include "cup_compile/resolve_pipeline_filter.hpp"
#include "cup_compile/type_keys_filter.hpp"

namespace cup_compile {

/// The compiler, as a codeupipe pipeline.
class CompilePipeline : public codeupipe::PipelineOf<CompileRun> {
 public:
    CompilePipeline() {
        add_filter(ReadSourcesFilter());      // paths to tokens and declarations
        add_filter(ResolvePipelineFilter());  // the steps of the pipeline, in order
        add_filter(TypeKeysFilter());         // the keys, and the type of each
        add_filter(LowerStepsFilter());       // each step as a class on the struct
        add_filter(EmitModuleFilter());       // the text of the module
    }
};

}  // namespace cup_compile
