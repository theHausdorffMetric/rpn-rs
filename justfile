# rpn-rs — RPN calculator with exact fractions. `just gate` is the done-gate.

# show available recipes
default:
    @just --list

# the done-gate: formatting, lints, tests, docs (warnings denied), dependency audit, package check
gate:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets --no-default-features -- -D warnings
    cargo test
    cargo test --no-default-features
    RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
    cargo audit
    cargo publish --dry-run

# install the `rpn` binary from this checkout
install:
    cargo install --locked --path .
