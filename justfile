# Default just recipies
default:
  @just --list

# Run all survey-core tests
core-test-all:
  cargo test -p survey-core

# Run a specific survey-core test
core-test test:
  cargo test -p survey-core --test {{test}}

# Run survey-core doc tests
core-test-doc:
  cargo test -p survey-core --doc

# Run survey-core internal unit test
core-test-lib:
  cargo test -p survey-core --lib


