# Schemas

- `trew-standards-v1.schema.json`: standards.toml, generated from the
  library's types.
- `trew-results-v1.schema.json`: a results file, generated from the
  library's types.
- `trew-index-v2.schema.json`: a standard's index (`trew/index/v2`), with
  each rule's concern group, each group's title, each version pin and each
  word limit, which a repository commits and names in `[[adopt]] index`, generated
  from the library's types.
- `rules-report-v3.schema.json`: the report trew writes, copied from
  crates/board-plugin-rules/types/rules/report/v3.schema.json in
  crumbkit/board at commit ea6782a0908978e2e747b4d766fa9998a9203075. trew
  writes `board.version` as `trew <version>`, which this schema's pattern
  does not accept.

## Why the report schema is pinned at ea6782a0

The copy is the schema that the pinned compliance-site reads: the commit
that `COMPLIANCE_SITE_REV` names in `.github/workflows/ci.yml`
(471c6977) builds against a crumbkit/board commit whose
`rules/report/v3` schema is byte-identical to the one at ea6782a0. Newer
crumbkit/board schemas add results that trew never writes, so the copy
follows compliance-site rather than crumbkit/board's main. When
`COMPLIANCE_SITE_REV` moves, the same pull request copies the schema that
the new compliance-site commit reads.

`crates/trew/tests/schemas.rs` keeps the generated files equal to the
types; `SNAPSHOTS=overwrite` rewrites them.
