set shell := ["bash", "-cu"]

validate:
    cargo fmt --all --check
    cargo check --workspace --all-targets
    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings

doctor:
    @rustc --version
    @cargo --version
    @if command -v nvidia-smi >/dev/null; then nvidia-smi; else echo "notice: nvidia-smi not installed"; fi
    @if command -v vulkaninfo >/dev/null; then vulkaninfo --summary; else echo "notice: vulkaninfo not installed"; fi

run *args:
    cargo run -p liquid-light-desktop -- {{args}}

