// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "cup_syntax/tokenizer.hpp"

#include <string>
#include <vector>

#include "check.hpp"

using cup_syntax::Kind;
using cup_syntax::Source;
using cup_syntax::SyntaxError;
using cup_syntax::Tokenizer;

static std::vector<std::string> words(const std::string& text) {
    std::vector<std::string> out;
    for (const auto& token : Tokenizer::read("a.cpp", text).tokens) out.emplace_back(token.text);
    out.pop_back();
    return out;
}

using Words = std::vector<std::string>;

TEST(code_is_cut_into_tokens) {
    CHECK_EQ(words("a->b(1'000.5e-3, 'x') << \"s \\\" t\";"),
             (Words{"a", "->", "b", "(", "1'000.5e-3", ",", "'x'", ")", "<<", "\"s \\\" t\"", ";"}));
    CHECK_EQ(words("vector<vector<int>> v;"),
             (Words{"vector", "<", "vector", "<", "int", ">", ">", "v", ";"}));
    CHECK_EQ(words("0xE+1"), (Words{"0xE", "+", "1"}));
}

TEST(a_raw_string_is_one_token) {
    const std::string raw = "R\"x(a \" ) } )x\"";
    CHECK_EQ(words("f(" + raw + ")"), (Words{"f", "(", raw, ")"}));
}

TEST(a_comment_is_kept_apart_and_a_string_is_not_a_comment) {
    const Source source = Tokenizer::read("a.cpp", "int a; // one\n  /* two\n three */ int b;\n\"// no\";");
    CHECK_EQ(source.comments.size(), 2u);
    CHECK_EQ(source.comments[0].line, 1);
    CHECK_EQ(source.comments[0].col, 8);
    CHECK(!source.comments[0].alone);
    CHECK_EQ(source.comments[1].line, 2);
    CHECK(source.comments[1].alone);
    CHECK_EQ(source.at(3).line, 3);
}

TEST(the_preprocessor_gives_no_tokens_and_the_first_branch_is_read) {
    CHECK_EQ(words("#define A(x) { \\\n  (x\n#if X\na {\n#else\nb { {\n#endif\n}"), (Words{"a", "{", "}"}));
    CHECK_EQ(words("#if 0\na (\n#else\nb\n#endif\n"), (Words{"b"}));
    const Source source = Tokenizer::read("a.cpp", "#include <cmath>\n#  include \"a/b.hpp\" // why\n");
    CHECK_EQ(source.includes.size(), 2u);
    CHECK_EQ(source.includes[0].path, "<cmath>");
    CHECK_EQ(source.includes[1].path, "\"a/b.hpp\"");
    CHECK_EQ(source.comments.size(), 1u);
}

TEST(a_comment_in_a_line_of_the_preprocessor_is_not_code) {
    CHECK_EQ(words("#define A 1 /* it's (\n  two lines */\nb"), (Words{"b"}));
    CHECK_EQ(words("#define A(x) f( /* why */ \\\n  x)\nb"), (Words{"b"}));
    CHECK_EQ(words("#define A \"// it's\"\nb"), (Words{"b"}));
    CHECK_EQ(words("\"a\\\r\nb\" c"), (Words{"\"a\\\r\nb\"", "c"}));
}

TEST(what_has_no_end_is_an_error_with_its_place) {
    CHECK_THROWS(SyntaxError, "a string has no end", Tokenizer::read("a.cpp", "\"abc\n\""));
    CHECK_THROWS(SyntaxError, "a comment has no end", Tokenizer::read("a.cpp", "/* abc"));
    CHECK_THROWS(SyntaxError, "'{' is not closed", Tokenizer::read("a.cpp", "a { (b) "));
    CHECK_THROWS(SyntaxError, "')' closes nothing", Tokenizer::read("a.cpp", "a { b ) }"));
    try {
        Tokenizer::read("a.cpp", "a\n  }");
    } catch (const SyntaxError& error) {
        CHECK_EQ(error.line, 2);
        CHECK_EQ(error.col, 3);
    }
}

int main() { return check::run(); }
