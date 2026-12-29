// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/check_layout_filter.hpp"
#include "cup_add/name_components_filter.hpp"
#include "cup_add/parse_layout_arguments_filter.hpp"
#include "cup_add/read_layout_filter.hpp"
#include "cup_add/render_files_filter.hpp"
#include "cup_add/resolve_steps_filter.hpp"
#include "cup_add/stale_pipelines_filter.hpp"
#include "cup_add/write_files_filter.hpp"

namespace cup_add {

/// "codeupipe add --layout FILE": the components of a layout. The whole layout is checked before a file is
/// written.
class LayoutPipeline : public codeupipe::PipelineOf<AddRun> {
 public:
    LayoutPipeline() {
        add_filter(ParseLayoutArgumentsFilter());
        add_filter(ReadLayoutFilter());
        add_filter(CheckLayoutFilter());
        add_filter(NameComponentsFilter());
        add_filter(ResolveStepsFilter());
        add_filter(RenderFilesFilter());
        add_filter(WriteFilesFilter());
        add_filter(StalePipelinesFilter());
    }
};

}  // namespace cup_add
