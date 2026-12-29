// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/name_components_filter.hpp"
#include "cup_add/parse_arguments_filter.hpp"
#include "cup_add/refuse_existing_filter.hpp"
#include "cup_add/render_files_filter.hpp"
#include "cup_add/write_files_filter.hpp"

namespace cup_add {

/// "codeupipe add <kind> <name>": one component and its test.
class AddPipeline : public codeupipe::PipelineOf<AddRun> {
 public:
    AddPipeline() {
        add_filter(ParseArgumentsFilter());
        add_filter(NameComponentsFilter());
        add_filter(RefuseExistingFilter());
        add_filter(RenderFilesFilter());
        add_filter(WriteFilesFilter());
    }
};

}  // namespace cup_add
