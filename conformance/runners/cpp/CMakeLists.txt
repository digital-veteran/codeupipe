# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(cup_runner LANGUAGES CXX)

set(CUP_PACKAGES ${CMAKE_CURRENT_SOURCE_DIR}/../../../packages)
include(${CUP_PACKAGES}/codeupipe-cpp/cmake/checks.cmake)
add_subdirectory(${CUP_PACKAGES}/codeupipe-cpp codeupipe)

add_executable(cup-runner main.cpp)
target_include_directories(cup-runner PRIVATE ${CUP_PACKAGES}/codeupipe-syntax-cpp/include)
target_link_libraries(cup-runner PRIVATE codeupipe cup_checks)
set_target_properties(cup-runner PROPERTIES RUNTIME_OUTPUT_DIRECTORY $<1:${CMAKE_BINARY_DIR}>)
