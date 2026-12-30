// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include <algorithm>
#include <filesystem>
#include <fstream>
#include <map>
#include <string>
#include <vector>

#include "check.hpp"
#include "cup_lint/lint_config.hpp"
#include "cup_lint/lint_pipeline.hpp"

using cup_lint::Finding;
using cup_lint::LintPipeline;
using cup_lint::LintRun;
using Files = std::map<std::string, std::string>;
using Lines = std::vector<std::string>;

namespace fs = std::filesystem;

// A directory of its own for a test.
struct Folder {
    fs::path path;
    Folder() {
        static int count = 0;
        path = fs::temp_directory_path() /
               ("cup-lint-" + std::to_string(std::rand()) + "-" + std::to_string(++count));
        fs::create_directories(path);
    }
    ~Folder() { fs::remove_all(path); }
    Folder(const Folder&) = delete;
    Folder& operator=(const Folder&) = delete;

    void write(const std::string& name, const std::string& text) const {
        fs::create_directories((path / name).parent_path());
        std::ofstream(path / name) << text;
    }
};

static LintRun lint(const Files& files, LintRun run = {}) {
    const Folder folder;
    for (const auto& [name, text] : files) folder.write(name, text);
    run.paths = {folder.path.string()};
    LintRun out = LintPipeline().run(run);
    for (auto* list : {&out.findings, &out.suppressed}) {
        for (Finding& one : *list) one.path = fs::relative(one.path, folder.path).generic_string();
    }
    return out;
}

// "path:line:col rule" of each finding.
static Lines places(const std::vector<Finding>& findings) {
    Lines out;
    for (const Finding& one : findings) {
        out.push_back(one.path + ":" + std::to_string(one.line) + ":" + std::to_string(one.col) + " " +
                      one.rule);
    }
    return out;
}
static Lines found(const Files& files) { return places(lint(files).findings); }
static Lines in(const std::string& body) {
    return found({{"shop_test.cpp", "void f() {\n" + body + "\n}\n"}});
}

TEST(a_project_that_follows_the_rules_has_no_finding) {
    const LintRun run = lint({{"mark_bulk_filter.hpp",
                               "struct MarkBulkFilter : codeupipe::Filter {\n"
                               " void call(codeupipe::Payload& p) const override {\n"
                               "  if (p.has(\"a\")) p.insert(\"bulk\", true);\n }\n};\n"},
                              {"shop_pipeline.hpp",
                               "class ShopPipeline : public codeupipe::Pipeline {\n public:\n"
                               " ShopPipeline() { add_filter(MarkBulkFilter()); }\n};\n"}});
    CHECK_EQ(places(run.findings), Lines{});
    CHECK_EQ(run.report, "No findings.");
    CHECK_EQ(run.exit_code, 0);
}

TEST(i000_a_file_that_does_not_parse) {
    CHECK_EQ(found({{"a.cpp", "int a() {\n  return (1;\n}\n"}}), Lines{"a.cpp:3:1 CUP-I000"});
}

TEST(a003_a_local_class_is_not_a_step) {
    CHECK_EQ(in("struct L : Filter {};\np.add_filter(L());"), Lines{"shop_test.cpp:3:14 CUP-A003"});
    CHECK_EQ(in("struct L : Filter {};\np.add_filter(std::make_shared<L>(1));"),
             Lines{"shop_test.cpp:3:14 CUP-A003"});
    CHECK_EQ(in("struct L : Filter {};\nL step{1};\np->add_filter(std::move(step));"),
             Lines{"shop_test.cpp:4:25 CUP-A003"});
    CHECK_EQ(in("struct Q : Predicate {};\np.add_valve(Q{},\n A());"), Lines{"shop_test.cpp:3:13 CUP-A003"});
    CHECK_EQ(in("struct L : Filter {};\nauto a = L(); const auto b = a;\np.add_filter(b);"),
             Lines{"shop_test.cpp:4:14 CUP-A003"});
}

TEST(a003_what_is_not_followed) {
    CHECK_EQ(in("{ struct L : Filter {}; L step; }\nOther step;\np.add_filter(step);"), Lines{});
    CHECK_EQ(in("struct L : Filter {};\nL step; step = make();\np.add_filter(step);"), Lines{});
    CHECK_EQ(in("p.add_filter(given); p.add_filter(make(1)); p.add_filter(shop::DiscountFilter(0.1));"),
             Lines{});
    CHECK_EQ(found({{"a_test.cpp", "void f() { struct L {}; }\nvoid g() { p.add_filter(L()); }\n"}}),
             Lines{});
}

TEST(a005_a_plain_pipeline_is_not_a_step) {
    CHECK_EQ(in("p.add_pipeline(codeupipe::Pipeline());"), Lines{"shop_test.cpp:2:16 CUP-A005"});
    CHECK_EQ(in("codeupipe::Pipeline inner;\ninner.add_filter(A());\np.add_pipeline(std::move(inner));"),
             Lines{"shop_test.cpp:4:26 CUP-A005"});
    CHECK_EQ(in("p.add_pipeline(std::make_shared<PipelineOf<Order>>());"),
             Lines{"shop_test.cpp:2:16 CUP-A005"});
    CHECK_EQ(in("p.add_pipeline(ShopPipeline()); ShopPipeline named; p.add_pipeline(std::move(named));"),
             Lines{});
}

TEST(a_step_in_a_constructor_and_in_a_lambda_is_checked) {
    CHECK_EQ(found({{"shop_pipeline.hpp",
                     "struct ShopPipeline : codeupipe::Pipeline {\n ShopPipeline() {\n"
                     "  add_pipeline(Pipeline());\n }\n};\n"}}),
             Lines{"shop_pipeline.hpp:3:16 CUP-A005"});
    CHECK_EQ(in("auto g = [&] { p.add_pipeline(Pipeline{}); };"), Lines{"shop_test.cpp:2:31 CUP-A005"});
}

TEST(i003_a_filter_or_a_predicate_that_reads_state) {
    CHECK_EQ(
        found({{"a_filter.hpp",
                "struct AFilter : codeupipe::Filter {\n"
                " void call(Payload& p) const override { p.insert(\"n\", other_->state().executed()); }\n"
                " const codeupipe::State* seen_;\n void help() const { use(*seen_); }\n};\n"}}),
        (Lines{"a_filter.hpp:2:63 CUP-I003", "a_filter.hpp:4:27 CUP-I003"}));
    CHECK_EQ(found({{"a_tap.hpp",
                     "struct ATap : codeupipe::Tap {\n"
                     " void observe(const Payload&) const override { use(p.state()); }\n};\n"}}),
             Lines{});
}

TEST(i004_a_const_cast_of_the_payload) {
    CHECK_EQ(found({{"a_tap.hpp",
                     "struct ATap : codeupipe::Tap {\n void observe(const Payload& p) const override {\n"
                     "  const_cast<Payload&>(p).insert(\"a\", 1);\n  const_cast<int&>(x) = 1;\n }\n};\n"}}),
             Lines{"a_tap.hpp:3:3 CUP-I004"});
    CHECK_EQ(found({{"a_tap.hpp",
                     "struct ATap : codeupipe::Tap {\n void observe(const Payload& p) const override {\n"
                     "  const_cast;\n }\n};\n"}}),
             Lines{});
}

TEST(i005_i006_i007_one_primitive_in_a_file_with_its_name) {
    CHECK_EQ(found({{"steps.hpp",
                     "struct AFilter : codeupipe::Filter {};\nstruct Seen : codeupipe::TapOf<Order> {};\n"
                     "struct Plain {};\n"}}),
             (Lines{"steps.hpp:1:8 CUP-I006", "steps.hpp:2:8 CUP-I005", "steps.hpp:2:8 CUP-I006",
                    "steps.hpp:2:8 CUP-I007"}));
    CHECK_EQ(found({{"steps_test.cpp", "struct A : codeupipe::Filter {}; struct B : codeupipe::Filter {};"}}),
             Lines{});
}

TEST(the_snake_case_of_a_name) {
    using Names = cup_lint::AnalyzePrimitiveNamesFilter;
    CHECK_EQ(Names::snake_case("DiscountFilter"), "discount_filter");
    CHECK_EQ(Names::snake_case("HTTPGetFilter"), "http_get_filter");
    CHECK_EQ(Names::snake_case("V2Filter"), "v2_filter");
}

TEST(i008_logic_that_is_not_in_a_primitive_is_a_warning) {
    const Files files{
        {"shop.cpp",
         "static int pick(int a) {\n  for (;;) return a;\n}\nint plain() { return a ? 1 : 2; }\n"
         "struct Order {\n  int total() { while (true) {} }\n};\n"
         "void DiscountFilter::call(Payload&) const { if (a) {} }\n"
         "void Order::add() { if (a) {} }\nauto x = [] { if (a) {} };\n"}};
    LintRun run = lint(files);
    CHECK_EQ(places(run.findings), (Lines{"shop.cpp:1:12 CUP-I008", "shop.cpp:6:7 CUP-I008",
                                          "shop.cpp:9:13 CUP-I008", "shop.cpp:10:6 CUP-I008"}));
    CHECK_EQ(run.exit_code, 0);
    CHECK(run.report.ends_with("\nNo findings. 4 warnings."));
    LintRun strict;
    strict.strict = true;
    CHECK_EQ(lint(files, strict).exit_code, 1);
    LintRun off;
    off.disable = {"CUP-I008"};
    CHECK_EQ(places(lint(files, off).findings), Lines{});
}

TEST(a_marker_allows_a_finding_and_one_that_allows_nothing_is_stale) {
    const LintRun run = lint({{"shop_test.cpp",
                               "void f() {\n p.add_pipeline(Pipeline());  // cup: allow-anonymous a test\n"
                               " // cup: allow-anonymous\n p.add_pipeline(Pipeline());\n"
                               " p.add_pipeline(  // cup: allow-anonymous\n   Pipeline());\n"
                               " p.add_pipeline(Pipeline());  // cup: allow-plain\n"
                               " auto s = \"// cup: allow-name\";\n}\n"}});
    CHECK_EQ(places(run.findings), (Lines{"shop_test.cpp:7:17 CUP-A005", "shop_test.cpp:7:34 CUP-I009"}));
    CHECK_EQ(run.suppressed.size(), 3u);
    CHECK(run.report.ends_with("1 finding (3 suppressed). 1 warning."));
    CHECK_EQ(run.exit_code, 1);
}

TEST(files_are_collected_and_excluded) {
    const std::string bad = "int f() { if (a) {} }";
    const Files files{
        {"a.cpp", bad},       {"b/c.h", bad},        {"vendor/x.cpp", bad},       {".git/x.cpp", bad},
        {"build/x.cpp", bad}, {"notes.txt", "(((("}, {"build/CMakeCache.txt", ""}};
    CHECK_EQ(found(files), (Lines{"a.cpp:1:5 CUP-I008", "b/c.h:1:5 CUP-I008"}));
    LintRun run;
    run.exclude = {"*/b/*"};
    CHECK_EQ(places(lint(files, run).findings), Lines{"a.cpp:1:5 CUP-I008"});
    run = {};
    run.paths = {"no/such/path"};
    run = LintPipeline().run(run);
    CHECK_EQ(run.exit_code, 2);
    CHECK_EQ(run.error_report, "error: no/such/path: no such file or directory\n");
}

TEST(a_glob_follows_fnmatch) {
    using Drop = cup_lint::DropExcludedFilter;
    CHECK(Drop::matches("a/b.cpp", "*.cpp") && Drop::matches("abc", "a?c") && Drop::matches("a1", "a[0-9]"));
    CHECK(Drop::matches("ab", "a[!0-9]") && Drop::matches("a[", "a[") && Drop::matches("a]", "a[]b]") &&
          !Drop::matches("abc", "ab"));
}

TEST(the_config_file_is_read_and_checked) {
    const Folder folder;
    const auto read = [&](const std::string& text) {
        folder.write("cup.config.json", text);
        return cup_lint::read_lint_config((folder.path / "cup.config.json").string());
    };
    CHECK_EQ(read(R"({"other": 1, "lint": {"paths": ["a"], "disable": ["CUP-I008"]}})")->paths, Lines{"a"});
    CHECK_EQ(read("{}")->paths, Lines{});
    CHECK(!cup_lint::read_lint_config((folder.path / "none.json").string()));
    CHECK_THROWS(std::invalid_argument, "unknown key 'path'", read(R"({"lint": {"path": []}})"));
    CHECK_THROWS(std::invalid_argument, "must be a list of strings", read(R"({"lint": {"paths": [1]}})"));
    CHECK_THROWS(std::invalid_argument, "is not valid JSON", read("{"));
}

int main() { return check::run(); }
