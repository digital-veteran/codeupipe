// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <filesystem>
#include <fstream>
#include <iterator>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

#include "cup_syntax/json.hpp"

namespace cup_lint {

/// The file that holds the settings of the project's tools.
inline constexpr const char* config_name = "cup.config.json";

/// The lint section of the config file.
struct LintConfig {
    std::vector<std::string> paths;
    std::vector<std::string> exclude;
    std::vector<std::string> disable;
};

/// Reads the lint section of the config file at path, or gives nothing when the file is not there. A key of
/// the section that the linter does not read is an error, so the file cannot hold a setting that does
/// nothing. Other sections of the file are for other tools.
// cup: allow-plain the edge of the program: it reads a file before the pipeline runs
inline std::optional<LintConfig> read_lint_config(const std::string& path) {
    using codeupipe::Value;
    std::ifstream file(path, std::ios::binary);
    if (!file) {
        if (std::filesystem::exists(path)) throw std::invalid_argument(path + ": cannot be read");
        return std::nullopt;
    }
    Value root;
    try {
        root = cup_syntax::JsonReader::read(std::string(std::istreambuf_iterator<char>(file), {}));
    } catch (const std::invalid_argument& error) {
        throw std::invalid_argument(path + " is not valid JSON: " + error.what());
    }
    if (!root.is_map()) throw std::invalid_argument(path + " must hold a JSON object");
    LintConfig config;
    const auto section = root.as_map().find("lint");
    if (section == root.as_map().end()) return config;
    if (!section->second.is_map()) throw std::invalid_argument(path + ": lint must be an object");
    const std::map<std::string, std::vector<std::string>*> keys{
        {"paths", &config.paths}, {"exclude", &config.exclude}, {"disable", &config.disable}};
    for (const auto& [key, value] : section->second.as_map()) {
        const auto slot = keys.find(key);
        if (slot == keys.end()) {
            throw std::invalid_argument(path + ": lint: unknown key '" + key +
                                        "' (the keys are paths, exclude, disable)");
        }
        const std::string wrong = path + ": lint." + key + " must be a list of strings";
        if (!value.is_list()) throw std::invalid_argument(wrong);
        for (const Value& item : value.as_list()) {
            if (!item.is_string()) throw std::invalid_argument(wrong);
            slot->second->push_back(item.as_string());
        }
    }
    return config;
}

}  // namespace cup_lint
