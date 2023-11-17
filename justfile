
#set shell := ["fish", "-c"]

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
    echo Building rot3d web app
    trunk build
    #cargo build --release --lib --target wasm32-unknown-unknown
    #echo Generating JS bindings for the wasm file
    #wasm-bindgen "target/wasm32-unknown-unknown/release/rot3d.wasm" --out-dir docs --no-modules --no-typescript
    #echo Optimizing the wasm file
    #wasm-opt "docs/rot3d_bg.wasm" -O2 --fast-math -o "docs/rot3d_bg.wasm"

@oldbweb:
    echo Building rot3d webapp
    cd {{justfile_directory()}}; ./build_web.sh

alias rw := rweb
# Run web app
@rweb:
    echo Running rot3d web app
    firefox 127.0.0.1:8080 &
    basic-http-server --addr 127.0.0.1:8080 {{justfile_directory()}}/dist

alias r := run
# Run rot3d App
run:
    #! /bin/sh
    echo Running GUI...
    if [[ $(grep -ci nixos /etc/lsb-release) > 1 ]]; then
      nix-shell shell.nix --command "cargo r"
    else
      cargo r --release
    fi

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

alias c := check
# Standard checks
@check:
    cargo check

# Clippy checks
@cl:
    cargo clippy -- -D warnings -W clippy::pedantic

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
