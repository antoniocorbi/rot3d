
set shell := ["fish", "-c"]

# List this help
@default:
    just --list

# Update packages
@update:
    cargo update

# Where are we?
system-info:
  @echo "This is an {{arch()}} machine".

# Build rot3d App
alias b := build
@build:
    echo Building rot3d app
    cargo b

# Run rot3d App
alias r := run
run:
    cargo run

# Count lines of code
@sloc:
    tokei src/

# List files in src
@lf:
    for f in src/*.rs \
      ls -l $f \
    end

# Find source files
@ff:
    find {{invocation_directory()}}/src -name \*.rs -exec rustfmt {} \;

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
