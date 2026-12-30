// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// cup-add is "codeupipe add" for C++ (conformance/ADD.md).
//
//     cup-add <kind> <name> [dir] [--description TEXT]
//     cup-add --layout cup.layout.yaml
//
// It runs in the root of the project and prints each file that it made. Exit code: 0 the files are made, 1 a
// file exists, 2 the arguments cannot be used. With 1 or 2 nothing is written. With --layout, a file that
// exists is kept.
#include <algorithm>
#include <exception>
#include <filesystem>
#include <iostream>
#include <string>

#include "cup_add/add_pipeline.hpp"
#include "cup_add/layout_pipeline.hpp"

// cup: allow-plain the entry of the program: it runs the pipeline and prints what it did
static int run(cup_add::AddRun given) {
    const bool layout = std::ranges::any_of(
        given.args, [](const std::string& arg) { return arg == "--layout" || arg.starts_with("--layout="); });
    const cup_add::AddRun done =
        layout ? cup_add::LayoutPipeline().run(given) : cup_add::AddPipeline().run(given);
    for (const std::string& path : done.kept) {
        std::cerr << path << " exists, kept";
        if (std::ranges::find(done.stale, path) != done.stale.end()) {
            std::cerr << ", and its steps are not those of the layout. Change the file: the command does not "
                         "write it "
                         "again.";
        }
        std::cerr << "\n";
    }
    for (const std::string& path : done.written) std::cout << path << "\n";
    return 0;
}

int main(int argc, char** argv) {
    try {
        cup_add::AddRun given;
        given.root = std::filesystem::current_path().string();
        given.args.assign(argv + 1, argv + argc);
        return run(given);
    } catch (const cup_add::Refusal& refusal) {
        std::cerr << refusal.what() << "\n";
        return refusal.exit_code;
    } catch (const std::exception& error) {
        std::cerr << error.what() << "\n";
        return 2;
    }
}
