# List this help
@default:
    just --list

# Update packages
@update:
  cargo update


# Build rot3d App
alias b := build
@build:
  echo Building rot3d app
  cargo b

# Run rot3d App
alias r := run
run:
  cargo run

# Clean leftovers
@clean:
  cargo clean
  find . -name "*~" -delete

## Docs  ------------------------------------------------------------------

# Generate docs
@doc:
  cargo doc

## Tests ------------------------------------------------------------------

# test everything
alias ta := test-all
test-all:
  cargo nextest run

alias tl := test-list
test-list:
  cargo nextest list

# run a specific test
test TEST:
  ./test --test {{TEST}}
