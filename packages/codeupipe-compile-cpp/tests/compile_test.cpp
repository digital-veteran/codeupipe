// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>

#include "check.hpp"
#include "cup_compile/compile_pipeline.hpp"

namespace fs = std::filesystem;

static std::string compile(const std::string& path, const std::string& pipeline, const std::string& name) {
    cup_compile::CompileRun run;
    run.paths = {path};
    run.pipeline = pipeline;
    run.name_space = name;
    return cup_compile::CompilePipeline().run(run).module;
}

// Set UPDATE_EXPECTED=1 to write the expected modules again, and read the difference.
static void expect_module(const std::string& name, const std::string& pipeline) {
    const std::string got = compile(CUP_TESTS "/fixtures/" + name, pipeline, "compiled_" + name);
    const std::string path = CUP_TESTS "/expected/" + name + ".hpp";
    if (std::getenv("UPDATE_EXPECTED") != nullptr) std::ofstream(path, std::ios::binary) << got;
    std::ifstream file(path, std::ios::binary);
    std::istringstream lines(got);
    int number = 1;
    for (std::string want, line; std::getline(file, want); ++number) {
        std::getline(lines, line);
        if (want.ends_with('\r')) want.pop_back();  // a checkout of Windows
        CHECK_EQ(name + ":" + std::to_string(number) + ": " + line,
                 name + ":" + std::to_string(number) + ": " + want);
    }
    CHECK(lines.peek() == std::istringstream::traits_type::eof());
}

TEST(the_compiler_writes_the_expected_modules) {
    expect_module("pricing", "PricingPipeline");
    expect_module("ledger", "LedgerPipeline");
    expect_module("everything", "EverythingPipeline");
    expect_module("names", "NamesPipeline");
}

// The message of the refusal of P, or "".
static std::string refusal(const std::string& source, const std::string& pipeline = "P") {
    const fs::path path = fs::temp_directory_path() / ("cup-compile-" + std::to_string(std::rand()) + ".hpp");
    std::ofstream(path) << "#include \"codeupipe/codeupipe.hpp\"\n" + source;
    std::string message;
    try {
        compile(path.string(), pipeline, "refused");
    } catch (const cup_compile::Refusal& found) {
        message = found.what();
    }
    fs::remove(path);
    return message;
}

static const std::string one_step =
    "struct S : codeupipe::Filter { void call(codeupipe::Payload& p) const override {} };\n";

static std::string steps(const std::string& body) {
    return one_step + "struct P : codeupipe::Pipeline { P() { " + body + " } };\n";
}

static std::string filter(const std::string& body, const std::string& more = "") {
    return more +
           "\nstruct S : codeupipe::Filter {\n    std::string key;\n    S(std::string key_) : key(key_) "
           "{}\n" +
           "    void call(codeupipe::Payload& payload) const override { " + body + " }\n};\n" +
           "struct P : codeupipe::Pipeline { P() { add_filter(S(\"a\")); } };\n";
}

struct Shape {
    const char* name;
    std::string source;
    std::string message;
};

static void refused(const std::vector<Shape>& shapes) {
    for (const Shape& shape : shapes) {
        const std::string message = refusal(shape.source);
        if (message.find(shape.message) != std::string::npos) continue;
        check::fail(__FILE__, __LINE__,
                    std::string(shape.name) + ": want \"" + shape.message + "\", got \"" + message + "\"");
    }
}

TEST(a_use_of_the_payload_that_plain_data_does_not_have_is_refused) {
    refused({
        {"another method", filter("payload.lineage();"), "is not in plain data"},
        {"a copy that is not kept", filter("payload.copy().to_dict();"), "is kept in a name"},
        {"a merge from elsewhere", filter("payload.merge(other());", "codeupipe::Payload other();"),
         "did not make"},
        {"given to a function", filter("keep(payload);", "void keep(int);"), "given to other code"},
        {"captured", filter("auto f = [&payload] { return 1; }; f();"), "given to other code"},
        {"a cast", filter("const_cast<codeupipe::Payload&>(payload).remove(\"a\");"), "given to other code"},
        {"a chain", filter("payload.insert(\"a\", 1).insert(\"b\", 2);"), "not in a chain"},
        {"a list with no type", filter("payload.insert(\"a\", {1, 2});"), "write the type of the value"},
        {"a key from a function", filter("payload.has(name());", "std::string name();"),
         "not text in the code"},
        {"a key from the data", filter("for (auto k : {\"a\"}) payload.remove(k);"), "not text in the code"},
        {"a key two times", filter("payload.merge({{\"a\", 1}, {\"a\", 2}});"), "two times in one merge"},
        {"the name again", filter("{ int payload = 1; (void)payload; }"), "a name of its own"},
        {"a new Payload", filter("codeupipe::Payload one;"), "given to other code"},
        {"another part", filter("codeupipe::State state;"), "is not in plain code"},
    });
}

TEST(a_name_that_can_be_two_things_is_refused) {
    const std::string shop = "namespace shop { constexpr double rate = 2; }";
    const std::string two =
        "namespace a { constexpr const char* k = \"x\"; } namespace b { constexpr const char* k = \"y\"; }";
    refused({
        {"a local that hides the key", filter("const std::string key = \"b\"; payload.remove(key);"),
         "not text"},
        {"a loop that hides the key",
         filter("for (const auto& key : std::vector<std::string>{\"b\"}) payload.remove(key);"), "not text"},
        {"a binding that hides the key", filter("const auto [key, n] = pair(); payload.remove(key);"),
         "not text"},
        {"a local that hides a constant",
         filter("const std::string k = \"b\"; payload.remove(k);", "constexpr const char* k = \"a\";"),
         "not text"},
        {"a key that the constructor computes",
         "struct S : codeupipe::Filter { std::string k; S(std::string a) : k(std::move(a) + \"!\") {} "
         "void call(codeupipe::Payload& p) const override { p.remove(k); } };\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S(\"a\")); } };",
         "not text"},
        {"a key of two namespaces", filter("payload.remove(b::k);", two), "not text"},
        {"a local with the name of a constant",
         filter("double rate = shop::rate; payload.insert(\"a\", rate);", shop), "also a name in this code"},
        {"a function of two namespaces",
         filter("payload.insert(\"a\", b::f(1));",
                "namespace a { double f(int) { return 1; } } namespace b { double f(double) { return 2; } }"),
         "declared in two namespaces"},
        {"the key of a KeyPredicate in two texts",
         "constexpr const char* k = \"a\" \"b\";\n" + steps("add_valve(codeupipe::KeyPredicate(k), S());"),
         "is not text in the code"},
    });
}

TEST(a_step_that_is_not_plain_code_is_refused) {
    refused({
        {"a variable", filter("payload.insert(\"a\", count);", "int count = 1;"), "variable of the program"},
        {"a static", filter("static int n = 0; payload.insert(\"a\", ++n);"), "keeps a value between runs"},
        {"a static in a function",
         filter("payload.insert(\"a\", next());", "int next() { static int n = 0; return ++n; }"),
         "keeps a value between runs"},
        {"a mutable member of a helper",
         filter("payload.insert(\"a\", Count().n);", "struct Count { mutable int n = 0; };"),
         "keeps a value between runs"},
        {"a static member",
         "struct S : codeupipe::Filter { static inline int n = 0; void call(codeupipe::Payload&) const "
         "override {} "
         "};\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S()); } };",
         "keeps a value between runs"},
        {"a pointer",
         "struct S : codeupipe::Filter { std::shared_ptr<int> n; void call(codeupipe::Payload&) const "
         "override {} "
         "};\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S()); } };",
         "a step with a pointer"},
        {"a mutable member",
         "struct S : codeupipe::Filter { mutable int n = 0; void call(codeupipe::Payload&) const override {} "
         "};\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S()); } };",
         "does not change its settings"},
        {"a body elsewhere",
         "struct S : codeupipe::Filter { void call(codeupipe::Payload&) const override; };\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S()); } };",
         "is not in its class"},
        {"another base",
         "struct B {}; struct S : codeupipe::Filter, B { void call(codeupipe::Payload&) const override {} "
         "};\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S()); } };",
         "another base class"},
        {"a template",
         "template <int N> struct S : codeupipe::Filter { void call(codeupipe::Payload&) const override {} "
         "};\n"
         "struct P : codeupipe::Pipeline { P() { add_filter(S<1>()); } };",
         "make each step as"},
        {"another step",
         filter("T().call(payload);",
                "struct T : codeupipe::Filter { void call(codeupipe::Payload&) const override {} };"),
         "a step that uses another step"},
        {"a name of the module", filter("payload.insert(\"a\", run());", "int run() { return 1; }"),
         "a name of the module"},
        {"a name of the module in a class",
         filter("payload.insert(\"a\", PData().a);", "struct PData { int a = 1; };"), "a name of the module"},
        {"unread code", filter("payload.has(\"a\";"), "p"},
    });
}

TEST(a_pipeline_that_does_more_than_add_steps_is_refused) {
    refused({
        {"a loop", steps("for (int i = 0; i < 2; ++i) add_filter(S());"), "only adds steps"},
        {"a condition", steps("if (true) add_filter(S());"), "only adds steps"},
        {"lineage", steps("observe(false, true);"), "lineage is not compiled"},
        {"a computed setting",
         "std::string name() { return \"a\"; }\n" +
             filter("", "").replace(filter("").find("S(\"a\")"), 6, "S(name())"),
         "as a literal"},
        {"a function that makes a step", "S make();\n" + steps("add_filter(make());"), "make each step as"},
        {"no source", steps("add_filter(Missing());"), "Give the file of each step"},
        {"a wrong role", steps("add_tap(S());"), "does not derive from codeupipe::Tap"},
        {"settings that it does not take", steps("add_filter(S(1));"), "takes these settings"},
        {"nested in itself", steps("add_pipeline(P());"), "nested in itself"},
        {"a plain pipeline", steps("add_pipeline(codeupipe::Pipeline());"), "Nest a named pipeline"},
        {"a hook inside",
         "struct H : codeupipe::Hook {};\nstruct N : codeupipe::Pipeline { N() { use_hook(H()); } };\n" +
             steps("add_pipeline(N());"),
         "a Hook on a nested pipeline"},
        {"a setting of the pipeline", "struct P : codeupipe::Pipeline { P(int) {} };",
         "with settings is not compiled"},
        {"a member", "struct P : codeupipe::Pipeline { int n = 1; };", "with members is not compiled"},
        {"another method", "struct P : codeupipe::Pipeline { P() {} void more() {} };", "only adds steps"},
        {"a constructor elsewhere", "struct P : codeupipe::Pipeline { P(); };", "not in the class"},
        {"data of its own", "struct D {}; struct P : codeupipe::PipelineOf<D> {};", "carries a Payload"},
        {"not a pipeline", "struct P {};", "does not derive from codeupipe::Pipeline"},
        {"two of one name", "struct P : codeupipe::Pipeline {}; namespace b { struct P {}; }",
         "declared two times"},
        {"a missing pipeline", "struct Q {};", "`P` has no source"},
    });
}

TEST(a_refusal_names_the_place) {
    const std::string message = refusal(steps("add_filter(Missing());"));
    CHECK(message.find(".hpp:3:") != std::string::npos);
}

int main() { return check::run(); }
