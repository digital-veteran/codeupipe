# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""The pricing example in C++, live and compiled, for examples.py."""

import os

_DRIVER = """#include "pricing.hpp"
int main() {{
    pricing::PricingData input;
    input.price = {price};
    input.qty = {qty};
    const pricing::PricingData result = pricing::run(input);
    std::cout << "result:   " << pricing::cup_to_dict(result) << "\\n";
}}
"""
_CMAKE = """cmake_minimum_required(VERSION 3.20)
project(cupexample LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)
add_executable(cupexample main.cpp)
"""


# cup: allow-plain the pricing example of one language, for the script examples.py
def languages(tools):
    exe = ".exe" if os.name == "nt" else ""

    def build(source, folder, target):
        """The path of the program that CMake builds."""
        tools.output(["cmake", "-S", source, "-B", folder, "-DCMAKE_BUILD_TYPE=Release"])
        tools.output(["cmake", "--build", folder, "--config", "Release", "--target", target, "--parallel"])
        return next(path for path in (folder / (target + exe), folder / "Release" / (target + exe)) if path.exists())

    def cpp(work):
        packages = tools.REPO / "packages"
        live = tools.output([build(packages / "codeupipe-cpp", work / "live", "pricing")])
        compiler = build(packages / "codeupipe-compile-cpp", work / "compiler", "codeupipe-compile")
        source = work / "source"
        tools.write(source / "main.cpp", _DRIVER.format(price=tools.PRICE, qty=tools.QTY))
        tools.write(source / "CMakeLists.txt", _CMAKE)
        tools.output([compiler, packages / "codeupipe-cpp/examples/pricing", "PricingPipeline", "--namespace", "pricing",
                      "--out", source / "pricing.hpp"])
        return live, tools.output([build(source, work / "compiled", "cupexample")])

    return {"cpp": cpp}
