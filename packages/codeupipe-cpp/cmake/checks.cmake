# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
# The warnings and the sanitizers of the C++ packages of this repository.
# A project that uses codeupipe does not get them.
if(TARGET cup_checks)
    return()
endif()
if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "" FORCE)
endif()
option(CUP_SANITIZE "Build with the address and undefined behavior sanitizers" OFF)
option(CUP_SANITIZE_THREAD "Build with the thread sanitizer" OFF)

add_library(cup_checks INTERFACE)
if(MSVC)
    target_compile_options(cup_checks INTERFACE /W4 /WX /permissive- /utf-8 /EHsc)
else()
    target_compile_options(cup_checks INTERFACE -Wall -Wextra -Wpedantic -Wshadow -Werror)
    if(CMAKE_CXX_COMPILER_ID STREQUAL "GNU")
        # GCC 12 and 13 report false positives of these inside std::variant and std::string.
        target_compile_options(cup_checks INTERFACE -Wno-maybe-uninitialized -Wno-restrict -Wno-dangling-reference)
    endif()
    if(CUP_SANITIZE)
        target_compile_options(cup_checks INTERFACE -fsanitize=address,undefined -fno-sanitize-recover=all -g)
        target_link_options(cup_checks INTERFACE -fsanitize=address,undefined)
    elseif(CUP_SANITIZE_THREAD)
        target_compile_options(cup_checks INTERFACE -fsanitize=thread -g)
        target_link_options(cup_checks INTERFACE -fsanitize=thread)
    endif()
endif()
