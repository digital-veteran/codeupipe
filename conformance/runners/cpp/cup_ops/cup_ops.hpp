// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The steps of the cases: one type for each, with the names that the other runners use, so that the labels
// are the same.
#pragma once

#include "add_filter.hpp"
#include "append_filter.hpp"
#include "copy_filter.hpp"
#include "equals_predicate.hpp"
#include "fail_filter.hpp"
#include "fail_tap.hpp"
#include "fork_filter.hpp"
#include "has_filter.hpp"
#include "merge_filter.hpp"
#include "mutate_filter.hpp"
#include "nested_pipeline.hpp"
#include "noop_hook.hpp"
#include "noop_tap.hpp"
#include "record_hook.hpp"
#include "record_tap.hpp"
#include "remove_filter.hpp"
#include "run_again_filter.hpp"
#include "set_filter.hpp"
#include "sink.hpp"
#include "to_dict_filter.hpp"
#include "truthy_predicate.hpp"
