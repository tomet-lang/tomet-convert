# tomet-convert development tasks.

default:
    @just --list

build:
    cargo build --workspace

test:
    cargo test --workspace

clippy:
    cargo clippy --workspace --all-targets

# Generate and update all derived documentation across the workspace.
docs:
    cargo run -q -p tomet-convert -- .
    tomet format -i .

# Check that all documents parse, format cleanly, and match export targets.
docs-check:
    tomet check .
    tomet format --check .
    cargo run -q -p tomet-convert -- --check .
    twrit check .
    catasto check .
