# Schemas

- `trew-standards-v2.schema.json`: standards.toml, generated from the
  library's types.
- `trew-standards-v1.schema.json`: the earlier standards.toml, without
  `[[opt_out]]` and `[[not_applicable]]`, kept as trew 0.4.0 generated it.
- `trew-results-v1.schema.json`: a results file, generated from the
  library's types.
- `trew-index-v3.schema.json`: a standard's index (`trew/index/v3`), with
  each rule's concern group and profile, each group's title, each version
  pin and each word limit, which a repository commits and names in
  `[[adopt]] index`, generated from the library's types.
- `trew-index-v2.schema.json`: the earlier index, whose rules name no
  profile, kept as trew 0.4.0 generated it. trew still reads it.
- `trew-compliance-report-v1.schema.json`: the report `trew report --out`
  writes (`trew/compliance-report/v1`): the copy of `rules/report/v3`
  below with trew's id, `board.version` as `trew <version>`, the results
  `not_reported`, `opted_out` and `not_applicable`, each rule's `reason`, `link` and `declared_by`, and a
  group's counts of the three results. `crates/trew/tests/schemas.rs`
  writes it from that copy. The rows `trew report --json` prints are a
  different document, `trew/report/v2`, which `trew schemas show` prints.
- `trew-report-v2.schema.json`: the rows `trew report --json` prints
  (`trew/report/v2`), with the states `not_reported`, `opted_out` and
  `not_applicable`. It equals what `trew schemas show trew/report/v2`
  prints; `crates/trew-cli/tests/cli/out.rs` checks both.
- `trew-report-v1.schema.json`: the earlier rows, with four states, kept
  as trew 0.4.0 printed them. trew no longer prints them.
- `rules-report-v3.schema.json`: the report trew wrote before 0.5.0,
  which `trew-compliance-report-v1.schema.json` extends, copied from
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
