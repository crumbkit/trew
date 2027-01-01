# Working on trew

trew is a small, pull-based declarative standards scanner. Keep it small, fast,
and dependency-light.

Before pushing:

```sh
cargo fmt --check
CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo deny --locked check bans licenses sources
cargo shear
zizmor .
```
