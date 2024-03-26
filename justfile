
#set shell := ["fish", "-c"]

# Subject
subject := "pc"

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
    #trunk --config Trunk-upload.toml -v build
    trunk build --public-url=asignaturas/{{subject}}/rot3d

alias rw := rweb
# Run web app
@rweb:
    echo Serving rot3d WEB app...
    trunk serve --public-url=/

# Upload to web server
@upload: bweb
    echo Copying to Altea: https://www.dlsi.ua.es/asignaturas/{{subject}}/rot3d
    ssh altea.dlsi.ua.es "mkdir -p web-{{subject}}/rot3d"
    scp -r dist/* altea.dlsi.ua.es:web-{{subject}}/rot3d

alias r := run
# Run rot3d App
run:
    #! /bin/sh
    echo Running GUI...
    if [[ $(grep -ci nixos /etc/lsb-release) > 1 ]]; then
      nix-shell shell.nix --command "cargo r --release"
    else
      cargo r --release
    fi

# Count lines of code
@sloc:
    tokei src/

# List files in src
@lf:
    #! /bin/sh
    for f in src/*.rs
    do
      ls -l $f
    done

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
