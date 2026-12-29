# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(codeupipe VERSION 0.1.0 LANGUAGES CXX)

# The library is headers only and has no dependency: a project adds this
# directory and links codeupipe::codeupipe.
add_library(codeupipe INTERFACE)
add_library(codeupipe::codeupipe ALIAS codeupipe)
target_include_directories(codeupipe INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/include)
target_compile_features(codeupipe INTERFACE cxx_std_20)

if(PROJECT_IS_TOP_LEVEL)
    include(cmake/checks.cmake)
    find_package(Threads REQUIRED)
    enable_testing()

    add_executable(pricing examples/pricing/main.cpp)
    target_link_libraries(pricing PRIVATE codeupipe cup_checks)

    foreach(name value_test payload_test pipeline_test state_test hook_test key_predicate_test step_label_test
                 typed_pipeline_test refused_test pricing_test)
        add_executable(${name} tests/${name}.cpp)
        target_link_libraries(${name} PRIVATE codeupipe cup_checks Threads::Threads)
        add_test(NAME ${name} COMMAND ${name})
    endforeach()
endif()
