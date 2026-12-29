# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(codeupipe_lint LANGUAGES CXX)

include(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp/cmake/checks.cmake)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp codeupipe)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-syntax-cpp codeupipe-syntax)

add_executable(codeupipe-lint main.cpp)
target_include_directories(codeupipe-lint PRIVATE include)
target_link_libraries(codeupipe-lint PRIVATE codeupipe_syntax cup_checks)
install(TARGETS codeupipe-lint)

if(PROJECT_IS_TOP_LEVEL)
    enable_testing()
    add_executable(lint_test tests/lint_test.cpp)
    target_include_directories(lint_test PRIVATE include ../codeupipe-cpp/tests)
    target_link_libraries(lint_test PRIVATE codeupipe_syntax cup_checks)
    add_test(NAME lint_test COMMAND lint_test)
endif()
