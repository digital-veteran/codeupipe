// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <yaml-cpp/yaml.h>
#include <charconv>
#include <cstddef>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Reads the layout, in YAML or JSON (JSON is YAML), as a Value. A key that is two times in one mapping is
/// refused: yaml-cpp gives the two, with no message. So is a layout that has itself in it, by an alias, and
/// one with aliases of aliases, which can be small and stand for more values than the memory has.
///
/// Reads root and layout_path. Writes layout.
struct ReadLayoutFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        const std::string name = "The layout " + run.layout_path;
        const std::filesystem::path path = std::filesystem::path(run.root) / run.layout_path;
        std::ifstream file(path, std::ios::binary);
        if (!file || std::filesystem::is_directory(path))
            throw Refusal(name + " cannot be read: there is no such file.");
        const std::string text{std::istreambuf_iterator<char>(file), {}};
        YAML::Node node;
        try {
            node = YAML::Load(text);
        } catch (const YAML::Exception& error) {
            throw Refusal(name + " cannot be read: " + error.what());
        }
        if (!node.IsMap())
            throw Refusal(name + " is not a mapping. It starts with keys such as lang: and components:.");
        std::size_t values = 0;
        run.layout = value_of(node, name, values);
    }

 private:
    static codeupipe::Value value_of(const YAML::Node& node, const std::string& name, std::size_t& values,
                                     int depth = 0) {
        using codeupipe::Value;
        if (depth > 50) throw Refusal(name + " cannot be read: its lists and mappings are too deep.");
        if (++values > 100'000) throw Refusal(name + " cannot be read: it is too large.");
        if (node.IsSequence()) {
            Value::List list;
            for (const YAML::Node& item : node) list.push_back(value_of(item, name, values, depth + 1));
            return list;
        }
        if (node.IsMap()) {
            Value::Map map;
            for (const auto& entry : node) {
                const YAML::Node& key = entry.first;
                const std::string text = key.IsScalar() ? key.Scalar() : "(not a text)";
                if (!map.emplace(text, value_of(entry.second, name, values, depth + 1)).second) {
                    throw Refusal(name + ", line " + std::to_string(key.Mark().line + 1) + " has the key " +
                                  text + " two times in one mapping. Keep one.");
                }
            }
            return map;
        }
        return node.IsScalar() ? scalar(node) : Value();
    }

    // yaml-cpp gives each scalar as a text, and "!" as the tag of one in quotes. The types are those of YAML
    // 1.2: "yes" and "inf" are texts.
    static codeupipe::Value scalar(const YAML::Node& node) {
        const std::string& text = node.Scalar();
        if (node.Tag() == "!" || node.Tag() == "tag:yaml.org,2002:str") return text;
        if (text == "true" || text == "True" || text == "TRUE") return true;
        if (text == "false" || text == "False" || text == "FALSE") return false;
        if (text.find_first_of("0123456789") == std::string::npos) return text;
        double number = 0;
        const char* end = text.data() + text.size();
        if (std::from_chars(text.data(), end, number).ptr == end && !text.empty()) return number;
        return text;
    }
};

}  // namespace cup_add
