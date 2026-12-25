# rho

rho is a terminal coding agent built on [manifatura](https://github.com/manifatura/manifatura), a small Rust library for building agents into your own programs: a loop, typed hooks, and sessions kept as a tree. rho brings the model, the UI and the policy; manifatura runs the loop between them.

- rho uses manifatura as any app does, from crates.io. It composes the library's mechanisms and doesn't reimplement them.
- A feature rho needs that belongs in the library goes into manifatura first, as a mechanism that makes sense to an app that knows nothing about rho; rho moves to it once that crate is released. Until then a local `[patch.crates-io]` may point at a checkout, never committed.
- An agent may do what its tools, its env and allow/ask/deny rules permit; there is no "read-only" mode. Rules are not a security boundary; the sandbox is.
- App data rides on sessions as custom records, not new fields on tools or messages.
- What rho does and how it is configured is in `docs/`, one page a topic; `README.md` is the front page and links to them. A change people notice updates its page.

## Releases

A change people notice gets an entry under `## Unreleased` in `CHANGELOG.md`. A release is a pull request that sets `version` in `Cargo.toml` and turns `## Unreleased` into `## <version>`; after it merges, the `v<version>` tag publishes the binaries (dist, `.github/workflows/release.yml`) with that section as the notes. `dist plan` shows what a release would build.

## Checks

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before a change is done.
