# Schemas

- `trew-standards-v1.schema.json`: standards.toml, generated from the
  library's types.
- `trew-results-v1.schema.json`: a results file, generated from the
  library's types.
- `rules-report-v3.schema.json`: the report trew writes, copied from
  crates/board-plugin-rules/types/rules/report/v3.schema.json in
  crumbkit/board at commit ea6782a0908978e2e747b4d766fa9998a9203075. trew
  writes `board.version` as `trew <version>`, which this schema's pattern
  does not accept.

`crates/trew/tests/schemas.rs` keeps the generated files equal to the
types; `SNAPSHOTS=overwrite` rewrites them.
