// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <concepts>
#include <string_view>

namespace codeupipe {

/// What a pipeline can carry from step to step. Payload is the default. A type of your own can take its
/// place, such as the struct that your steps would use anyway:
///
///     struct Order {
///         double price;
///         bool bulk = false;
///         Order copy() const { return *this; }
///     };
///     PipelineOf<Order> pipeline;
///
/// The Pipeline asks one thing of it, copy(), for the copy that a run works on. The steps of that pipeline
/// then take the type, and a step for another type does not compile.
template <class P>
concept PipelineData = requires(const P& data) {
    { data.copy() } -> std::same_as<P>;
};

/// Lineage is kept only by a type that also has stamp(label), as Payload has.
template <class P>
concept KeepsLineage = requires(P& data, std::string_view label) { data.stamp(label); };

}  // namespace codeupipe
