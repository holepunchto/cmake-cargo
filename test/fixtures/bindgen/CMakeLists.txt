cmake_minimum_required(VERSION 3.27)

find_package(cmake-bare REQUIRED PATHS node_modules/cmake-bare)
find_package(cmake-cargo REQUIRED PATHS node_modules/cmake-cargo)

project(cargo_bindgen C)

add_library(answer_headers INTERFACE)

target_include_directories(
  answer_headers
  INTERFACE
    $<BUILD_INTERFACE:${CMAKE_CURRENT_LIST_DIR}/include>
    $<INSTALL_INTERFACE:include>
)

target_compile_definitions(
  answer_headers
  INTERFACE
    ANSWER=42
)

add_crate(HEADERS answer_headers)

add_bare_module(addon)

target_sources(
  ${addon}
  PRIVATE
    binding.c
)

target_link_libraries(
  ${addon}
  PRIVATE
    answer
)
