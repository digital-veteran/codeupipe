// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "cup_syntax/scanner.hpp"

#include <string>

#include "check.hpp"
#include "cup_syntax/tokenizer.hpp"

using namespace cup_syntax;

TEST(a_class_its_bases_its_members_and_its_methods_are_found) {
    const Source source = Tokenizer::read("a.hpp", R"(
namespace shop::prices {
class [[nodiscard]] RateFilter final : public codeupipe::Filter, private Base<int, A> {
 public:
    explicit RateFilter(std::string key, double rate = 0.5) : key_(std::move(key)), rate_{rate} { check(); }
    void call(codeupipe::Payload& payload) const override { if (true) { return; } }
    bool operator()(int) const;
    virtual ~RateFilter() = default;

 private:
    struct Inner { int x; };
    std::map<std::string, double> key_, other;
    static constexpr double rate_ = 1.5;
    int list_[3] = {1, 2, 3};
};
}
)");
    const Declarations found = Scanner(source).file();
    CHECK_EQ(found.namespaces, (std::vector<std::string>{"shop", "prices"}));
    CHECK_EQ(found.classes.size(), 1u);
    const Class& c = found.classes[0];
    CHECK_EQ(c.name, "RateFilter");
    CHECK_EQ(c.bases, (std::vector<std::string>{"codeupipe::Filter", "Base<int, A>"}));
    std::vector<std::string> functions, variables;
    for (const Function& f : c.functions) functions.push_back(f.name);
    for (const Variable& v : c.variables) variables.push_back(v.name);
    CHECK_EQ(functions, (std::vector<std::string>{"RateFilter", "call", "operator()", "~RateFilter"}));
    CHECK_EQ(variables, (std::vector<std::string>{"key_", "rate_", "list_"}));
    CHECK_EQ(c.classes.size(), 1u);
    const Function& made = c.functions[0];
    CHECK_EQ(made.parameters.size(), 2u);
    CHECK_EQ(made.parameters[1].name, "rate");
    CHECK_EQ(code_of(source, made.parameters[1].value), "0.5");
    CHECK_EQ(made.initializers.size(), 2u);
    CHECK_EQ(code_of(source, made.initializers[0].value), "std::move(key)");
    CHECK_EQ(code_of(source, *made.body), "check();");
    CHECK_EQ(code_of(source, c.functions[1].parameters[0].type), "codeupipe::Payload&");
    CHECK_EQ(code_of(source, c.variables[1].value), "1.5");
}

TEST(what_the_top_level_declares_is_found) {
    const Source source = Tokenizer::read("a.cpp", R"(
using std::string;
using Rate = double;
enum class Tier { gold };
struct Later;
template <class T, int N = 3> requires std::integral<T> && (N > 2)
T twice(T value) { return value * 2; }
const double kRate = 0.1;
inline constexpr int kCount{3};
void Shop::open(const Order&, int count) {}
static int next();
int main() { struct Local : Filter {}; }
)");
    const Declarations found = Scanner(source).file();
    std::string names;
    for (const Other& o : found.others) names += o.name + " ";
    for (const Function& f : found.functions) names += f.owner + "." + f.name + (f.body ? "! " : " ");
    for (const Variable& v : found.variables) names += v.name + "=" + code_of(source, v.value) + " ";
    CHECK_EQ(names, "string Rate Tier .twice! Shop.open! .next .main! kRate=0.1 kCount=3 ");
    CHECK_EQ(found.functions[1].parameters[0].name, "");
    CHECK_EQ(found.functions[1].parameters[1].name, "count");
    const auto local = Scanner(source).classes_in(*found.functions[3].body);
    CHECK_EQ(local.size(), 1u);
    CHECK_EQ(local[0].bases, (std::vector<std::string>{"Filter"}));
}

TEST(code_that_is_not_complete_does_not_stop_the_reader) {
    // The compiler refuses these. The reader must come to an end.
    for (const char* text : {"A() : a", "struct A { A() : a; };", "struct A", "template <", "class A : B<",
                             "void f()", "namespace", "requires", "operator", "x = ", "using", "typedef"}) {
        const Source source = Tokenizer::read("a.cpp", text);
        CHECK(Scanner(source).file().namespaces.empty());
    }
}

int main() { return check::run(); }
