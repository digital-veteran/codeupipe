// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The parts that the cases of conformance/add/cases.json do not judge.
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

#include "check.hpp"
#include "cup_add/add_pipeline.hpp"
#include "cup_add/layout_pipeline.hpp"

using cup_add::AddRun;
using cup_add::NameComponentsFilter;
using cup_add::Refusal;
using cup_add::StalePipelinesFilter;
namespace fs = std::filesystem;

// A project of its own for a test.
struct Project {
    fs::path path;
    Project() {
        static int count = 0;
        path = fs::temp_directory_path() /
               ("cup-add-" + std::to_string(std::rand()) + "-" + std::to_string(++count));
        fs::create_directories(path);
    }
    ~Project() { fs::remove_all(path); }
    Project(const Project&) = delete;
    Project& operator=(const Project&) = delete;

    AddRun add(std::vector<std::string> args) const {
        AddRun run;
        run.root = path.string();
        run.args = std::move(args);
        return cup_add::AddPipeline().run(run);
    }
    AddRun layout(const std::string& text) const {
        std::ofstream(path / "l.yaml") << text;
        AddRun run;
        run.root = path.string();
        run.args = {"--layout=l.yaml"};
        return cup_add::LayoutPipeline().run(run);
    }
    std::string read(const std::string& name) const {
        std::ifstream file(path / name);
        return {std::istreambuf_iterator<char>(file), {}};
    }
};

TEST(the_test_finds_the_component_from_any_directory) {
    const Project project;
    project.add({"filter", "Discount", "./src//pricing/"});
    CHECK(project.read("tests/discount_filter_test.cpp")
              .find("#include \"../src/pricing/discount_filter.hpp\"") != std::string::npos);
    project.add({"tap", "Audit", "tests/steps"});
    CHECK(project.read("tests/audit_tap_test.cpp").find("#include \"steps/audit_tap.hpp\"") !=
          std::string::npos);
}

TEST(a_description_stays_in_the_comment) {
    const Project project;
    project.add({"filter", "A", "--description=one\ntwo \\"});
    CHECK(project.read("a_filter.hpp").starts_with("// AFilter: one\n// two \\.\n#pragma once\n"));
}

TEST(an_argument_that_cannot_be_used_is_refused) {
    const Project project;
    CHECK_THROWS(Refusal, "needs a text", project.add({"filter", "A", "--description"}));
    CHECK_THROWS(Refusal, "Too many arguments", project.add({"filter", "A", "b", "c"}));
    CHECK_THROWS(Refusal, "Unknown option --desc", project.add({"filter", "A", "--desc", "x"}));
    CHECK(fs::is_empty(project.path));
}

TEST(a_scalar_of_yaml_has_its_type) {
    const Project project;
    CHECK_THROWS(Refusal, "has no name",
                 project.layout("lang: cpp\ncomponents: [{kind: filter, name: 12}]\n"));
    CHECK_EQ(project.layout("lang: \"cpp\"\ncomponents: [{kind: tap, name: 'true'}]\n").written,
             (std::vector<std::string>{"true_tap.hpp", "tests/true_tap_test.cpp"}));
    CHECK_THROWS(Refusal, "cannot be read", project.layout("lang: [cpp"));
}

TEST(the_steps_of_a_pipeline_are_compared_without_their_arguments) {
    const std::vector<cup_add::StepCall> calls{{"add_filter", {"AFilter"}},
                                               {"add_valve", {"QPredicate", "BFilter"}}};
    CHECK(StalePipelinesFilter::has_steps(
        "P() { // add_tap(No());\n add_filter(shop::AFilter{0.1, f(2)});\n"
        "add_valve(QPredicate(\"add_tap(\"), std::make_shared<BFilter>(1)); }",
        calls));
    CHECK(!StalePipelinesFilter::has_steps("add_valve(QPredicate(), BFilter()); add_filter(AFilter());",
                                           calls));
    CHECK(!StalePipelinesFilter::has_steps("add_filter(AFilter()", calls));
}

int main() { return check::run(); }
