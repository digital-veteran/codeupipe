# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
cmake_minimum_required(VERSION 3.20)
project(codeupipe_syntax LANGUAGES CXX)

if(NOT TARGET codeupipe)
    include(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp/cmake/checks.cmake)
    add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../codeupipe-cpp codeupipe)
endif()

add_library(codeupipe_syntax INTERFACE)
target_include_directories(codeupipe_syntax INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/include)
target_link_libraries(codeupipe_syntax INTERFACE codeupipe)

if(PROJECT_IS_TOP_LEVEL)
    enable_testing()
    foreach(name json_test tokenizer_test scanner_test)
        add_executable(${name} tests/${name}.cpp)
        target_include_directories(${name} PRIVATE ../codeupipe-cpp/tests)
        target_link_libraries(${name} PRIVATE codeupipe_syntax cup_checks)
        add_test(NAME ${name} COMMAND ${name})
    endforeach()
endif()
