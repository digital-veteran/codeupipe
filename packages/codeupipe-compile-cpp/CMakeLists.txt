# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(codeupipe_compile LANGUAGES CXX)

include(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp/cmake/checks.cmake)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp codeupipe)
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-syntax-cpp codeupipe-syntax)

# The compiler has the text of the Value of the runtime in it.
set(value_header ${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp/include/codeupipe/value.hpp)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${value_header})
file(READ ${value_header} CUP_VALUE_SOURCE)
configure_file(value_source.hpp.in generated/cup_compile/value_source.hpp @ONLY)

add_library(cup_compile INTERFACE)
target_include_directories(cup_compile INTERFACE include ${CMAKE_CURRENT_BINARY_DIR}/generated)
target_link_libraries(cup_compile INTERFACE codeupipe_syntax)

add_executable(codeupipe-compile main.cpp)
target_link_libraries(codeupipe-compile PRIVATE cup_compile cup_checks)
set_target_properties(codeupipe-compile PROPERTIES RUNTIME_OUTPUT_DIRECTORY $<1:${CMAKE_BINARY_DIR}>)
install(TARGETS codeupipe-compile)

if(PROJECT_IS_TOP_LEVEL)
    enable_testing()
    foreach(name compile_test same_output_test)
        add_executable(${name} tests/${name}.cpp)
        target_include_directories(${name} PRIVATE tests ../codeupipe-cpp/tests)
        target_link_libraries(${name} PRIVATE cup_compile cup_checks)
        target_compile_definitions(${name} PRIVATE CUP_TESTS="${CMAKE_CURRENT_SOURCE_DIR}/tests"
                                   _CRT_SECURE_NO_WARNINGS)
        add_test(NAME ${name} COMMAND ${name})
    endforeach()
endif()
