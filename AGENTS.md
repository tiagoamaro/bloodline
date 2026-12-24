Run Blood commands from `blood/` (`package.blood` + `.blood` files).
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after edits (both auto-sync disk).

Run `cargo fmt --check`, `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings` from `rust/` after Rust edits. Keep both implementations consistent when changing gameplay or controls.

Keep `README.md` current in the same commit as each change to features, controls, setup or development workflows. Refresh the affected ASCII and pixel-art screenshots under `previews/` using the README commands when the visible interface changes.
