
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

# Build web app
alias bw := bweb
@bweb:
    echo Building rot3d webapp
    cd {{justfile_directory()}}; ./build_web.sh

# Run web app
alias rw := rweb
@rweb:
    echo Running rot3d web app
    basic-http-server --addr 127.0.0.1:8080 {{justfile_directory()}}/docs &
    firefox 127.0.0.1:8080

# Run rot3d App
alias r := run
run:
    cargo run

# Count lines of code
@sloc:
    tokei src/

# List files in src
@lf:
    #! /usr/bin/fish
    for f in src/*.rs
      ls -l $f
    end

@ff:
    find {{invocation_directory()}}/src -name \*.rs -exec ls -l {} \;

# Format source files
@format:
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
