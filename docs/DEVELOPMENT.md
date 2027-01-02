# Development

Building from source requires Rust 1.88+ and Cargo. Run commands from the repository root.

| Need | Command |
| --- | --- |
| Build the CLI | `cargo build --release --locked` |
| Install the test runner | `cargo install cargo-nextest --locked` |
| Run tests | `cargo nextest run --workspace --all-targets --locked` |
| Check formatting | `cargo fmt --all --check` |
| Run Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Try two formats with local sample files | [Corpus demonstration](USAGE.md#try-a-two-format-corpus) |

The release binary is `target/release/sibilla-b`. See the [architecture](ARCHITECTURE.md) for the crate layout.
