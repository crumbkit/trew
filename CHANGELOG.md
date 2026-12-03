# Changelog

## Unreleased

- `trew check`, `trew list` and `trew validate` read standards.toml
  (`trew/standards/v1`), the rust-standards and typescript-standards
  adoption maps it adopts, and the rules its imports print.
- `trew check --out <file>` writes the `rules/report/v3` document that
  compliance-site builds its page from, replacing the earlier file only
  once the run is done.
- The `trew` library holds the `Format`, `RuleSource`, `CheckKind` and
  `ReportWriter` traits, and a `Registry` that a team's own binary passes to
  `trew::cli::run`.
