# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(codeupipe_add LANGUAGES CXX)

include(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp/cmake/checks.cmake)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp codeupipe)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-syntax-cpp codeupipe-syntax)

# The YAML reader, for --layout: that of the machine, or else the source of
# yaml-cpp 0.9.0, which is downloaded one time.
find_package(yaml-cpp 0.8 QUIET)
if(NOT TARGET yaml-cpp::yaml-cpp)
    include(FetchContent)
    set(YAML_CPP_BUILD_TOOLS OFF CACHE BOOL "" FORCE)
    set(YAML_CPP_INSTALL OFF CACHE BOOL "" FORCE)
    FetchContent_Declare(yaml-cpp
        GIT_REPOSITORY https://github.com/jbeder/yaml-cpp
        GIT_TAG 56e3bb550c91fd7005566f19c079cb7a503223cf # yaml-cpp-0.9.0
        SYSTEM)
    FetchContent_MakeAvailable(yaml-cpp)
endif()

add_executable(cup-add main.cpp)
target_include_directories(cup-add PRIVATE include)
target_link_libraries(cup-add PRIVATE codeupipe_syntax yaml-cpp::yaml-cpp cup_checks)
set_target_properties(cup-add PROPERTIES RUNTIME_OUTPUT_DIRECTORY $<1:${CMAKE_BINARY_DIR}>)
install(TARGETS cup-add)

if(PROJECT_IS_TOP_LEVEL)
    enable_testing()
    add_executable(add_test tests/add_test.cpp)
    target_include_directories(add_test PRIVATE include ../codeupipe-cpp/tests)
    target_link_libraries(add_test PRIVATE codeupipe_syntax yaml-cpp::yaml-cpp cup_checks)
    add_test(NAME add_test COMMAND add_test)
endif()
