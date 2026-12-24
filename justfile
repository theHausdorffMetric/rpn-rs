# rpn-rs — RPN calculator with exact fractions. `just check` is the done-gate.

# show available recipes
default:
    @just --list

# the done-gate: formatting, lints, tests, docs (warnings denied), dependency audit, package check
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets --no-default-features -- -D warnings
    cargo build --all-targets
    cargo test
    cargo test --no-default-features
    RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
    cargo audit --deny warnings
    cargo package --locked --allow-dirty

alias gate := check

# install the `rpn` binary from this checkout
install:
    cargo install --locked --path .
