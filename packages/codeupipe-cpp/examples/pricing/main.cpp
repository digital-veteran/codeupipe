// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Runs the pipeline with a Hook and shows its State.
#include <iostream>
#include <string>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "pricing_pipeline.hpp"
#include "print_steps_hook.hpp"

// cup: allow-plain the entry of the program: it prints the result
static void print(const char* name, const std::vector<std::string>& labels) {
    std::cout << name;
    for (const std::string& label : labels) std::cout << " " << label;
    std::cout << "\n";
}

int main() {
    PricingPipeline pipeline;
    pipeline.use_hook(PrintStepsHook());

    std::cout << "steps:\n";
    const codeupipe::Payload result = pipeline.run({{"price", 100}, {"qty", 12}});

    const codeupipe::State state = pipeline.state();
    std::cout << "result:   " << result.to_dict() << "\n";
    print("executed:", state.executed());
    print("skipped: ", state.skipped());
}
