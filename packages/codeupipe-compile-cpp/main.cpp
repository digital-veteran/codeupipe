// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// codeupipe-compile writes a codeupipe pipeline as plain C++.
//
//     codeupipe-compile PATH... PIPELINE [--out FILE] [--namespace NAME]
//
// The paths are the files, or the directories, of the pipeline and its steps. PIPELINE is the class of the
// pipeline. With no --out the code goes to stdout. Exit code: 0 the code is written, 1 the pipeline is
// refused, 2 the command could not run. With 1 or 2 nothing is written.
#include <cctype>
#include <exception>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

#include "cup_compile/compile_pipeline.hpp"

namespace {

// The name of the output file, as a name of C++: "pricing" for "out/pricing.hpp".
// cup: allow-plain the entry of the program: it reads the arguments
std::string namespace_of(const std::string& out) {
    std::string name = out.empty() ? "compiled" : std::filesystem::path(out).stem().string();
    for (char& c : name) {
        if (!std::isalnum(static_cast<unsigned char>(c))) c = '_';
    }
    return std::isdigit(static_cast<unsigned char>(name[0])) ? "cup_" + name : name;
}

// cup: allow-plain the entry of the program: it reads the arguments and writes the file
int run(const std::vector<std::string>& given) {
    cup_compile::CompileRun input;
    std::string out;
    for (std::size_t i = 0; i < given.size(); ++i) {
        if (given[i] == "--out" || given[i] == "--namespace") {
            if (i + 1 == given.size()) throw std::runtime_error(given[i] + " needs a value");
            (given[i] == "--out" ? out : input.name_space) = given[i + 1];
            ++i;
        } else if (given[i].starts_with("--")) {
            throw std::runtime_error("unknown option " + given[i]);
        } else {
            input.paths.push_back(given[i]);
        }
    }
    if (input.paths.size() < 2) {
        throw std::runtime_error("usage: codeupipe-compile PATH... PIPELINE [--out FILE] [--namespace NAME]");
    }
    input.pipeline = input.paths.back();
    input.paths.pop_back();
    if (input.name_space.empty()) input.name_space = namespace_of(out);
    const cup_compile::CompileRun done = cup_compile::CompilePipeline().run(input);
    if (out.empty()) {
        std::cout << done.module;
        return 0;
    }
    std::ofstream file(out, std::ios::binary);
    file << done.module;
    file.close();
    if (!file) throw std::runtime_error(out + ": cannot be written");
    return 0;
}

}  // namespace

int main(int argc, char** argv) {
    try {
        return run({argv + 1, argv + argc});
    } catch (const cup_compile::Refusal& refusal) {
        std::cerr << refusal.what() << "\n";
        return 1;
    } catch (const std::exception& error) {
        std::cerr << error.what() << "\n";
        return 2;
    }
}
