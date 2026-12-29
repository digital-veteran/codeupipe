// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <string_view>
#include <typeinfo>

#if __has_include(<cxxabi.h>)
#include <cxxabi.h>

#include <cstdlib>
#include <memory>
#endif

namespace codeupipe {

/// The label in the full name of a type: the name without its namespace, its enclosing class and its template
/// arguments. "shop::Wrapper<shop::Inner>" gives "Wrapper". A type with no name gives "anonymous".
inline std::string label_in(std::string_view name) {
    // MSVC writes the kind of the type first.
    for (std::string_view kind : {"class ", "struct "}) {
        if (name.starts_with(kind)) name.remove_prefix(kind.size());
    }
    // The last "::" that is outside of brackets. A local type has its function before it: "main::Step".
    std::size_t start = 0, end = name.size();
    int depth = 0;
    for (std::size_t at = 0; at < name.size(); ++at) {
        const char c = name[at];
        if (c == '<' && depth == 0) end = at;
        if (c == '<' || c == '(' || c == '{') ++depth;
        if (c == '>' || c == ')' || c == '}') --depth;
        if (depth == 0 && c == ':' && at + 1 < name.size() && name[at + 1] == ':') {
            start = at + 2;
            end = name.size();
        }
    }
    const std::string_view label = name.substr(start, end - start);
    const bool named = !label.empty() && label.find_first_of("{}()<>'`$ ") == std::string_view::npos;
    return named ? std::string(label) : "anonymous";
}

/// The label of a step: the name of its type. State and Hooks report a step by it.
inline std::string label_of(const std::type_info& type) {
#if __has_include(<cxxabi.h>)
    int status = 0;
    const std::unique_ptr<char, decltype(&std::free)> name(
        abi::__cxa_demangle(type.name(), nullptr, nullptr, &status), &std::free);
    return label_in(status == 0 ? name.get() : type.name());
#else
    return label_in(type.name());
#endif
}

}  // namespace codeupipe
