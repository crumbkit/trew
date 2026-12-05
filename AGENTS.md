# Agents

- Run the tests with `cargo nextest run --workspace --all-features`.
  .config/nextest.toml leaves out tests/compliance_site.rs, which needs a
  compliance-site binary. To run it, install the commit that
  `COMPLIANCE_SITE_REV` in .github/workflows/ci.yml names and pass its path
  in `TREW_COMPLIANCE_SITE`, with `--ignore-default-filter`.
- `SNAPSHOTS=overwrite` rewrites the golden files under
  crates/trew-cli/tests/golden, crates/trew-cli/docs/commands.md and the
  generated schemas in schemas/. Read the diff before you commit it.
- rust-standards.toml records where trew departs from the Rust standards.
  A change that adds a departure records it there.
- crumbkit-standards.toml binds the rules of crumbkit's standard to
  trew's files. A change to a crumbkit dependency updates it.
