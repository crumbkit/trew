# Schemas

- `trew-standards-v3.schema.json`: standards.toml, generated from the
  library's types.
- `trew-standards-v2.schema.json`: the earlier standards.toml, without
  `[[job]]`, kept as trew 0.7.0 generated it. trew still reads it.
- `trew-standards-v1.schema.json`: the earlier standards.toml, without
  `[[job]]`, `[[opt_out]]` and `[[not_applicable]]`, kept as trew 0.4.0
  generated it.
- `trew-results-v1.schema.json`: a results file, generated from the
  library's types.
- `trew-index-v5.schema.json`: a standard's index (`trew/index/v5`), with
  each rule's concern group and profile, each group's title, each version
  pin, each word limit, each Dependabot check and ecosystem, and each
  secrets check, which a repository commits and names in
  `[[adopt]] index`, generated from the library's types.
- `trew-index-v4.schema.json`: the earlier index, without secrets checks,
  kept as trew 0.6.2 generated it. trew still reads it.
- `trew-index-v3.schema.json`: the earlier index, without Dependabot
  checks, kept as trew 0.5.0 generated it. trew still reads it.
- `trew-index-v2.schema.json`: the earlier index, whose rules name no
  profile, kept as trew 0.4.0 generated it. trew still reads it.
- `trew-secrets-v1.schema.json`: `secrets.toml` (`trew/secrets/v1`), the
  record of each secret a repository uses or stores, generated from the
  library's types. It marks the keys a full record needs.
- `trew-compliance-report-v1.schema.json`: the report `trew report --out`
  writes (`trew/compliance-report/v1`): the copy of `rules/report/v3`
  below with trew's id, `board.version` as `trew <version>`, the results
  `not_reported`, `opted_out` and `not_applicable`, each rule's `reason`, `link` and `declared_by`, a
  group's counts of the three results, and the list `standards`, the version
  of each adopted standard. `standards` is not required, because trew 0.8.0
  and older wrote reports of this id without it (ADR 14). `crates/trew/tests/schemas.rs`
  writes it from that copy. The rows `trew report --json` prints are a
  different document, `trew/report/v3`, which `trew schemas show` prints.
- `trew-report-v3.schema.json`: the rows `trew report --json` prints
  (`trew/report/v3`), with `summary`, the count of rules in each state.
  It equals what `trew schemas show trew/report/v3` prints;
  `crates/trew-cli/tests/cli/out.rs` checks both.
- `trew-report-v2.schema.json`: the earlier rows, without `summary`, kept
  as trew 0.10.0 printed them. trew no longer prints them.
- `trew-report-v1.schema.json`: the earlier rows, with four states, kept
  as trew 0.4.0 printed them. trew no longer prints them.
- `rules-report-v3.schema.json`: the report trew wrote before 0.5.0,
  which `trew-compliance-report-v1.schema.json` extends, copied from
  crates/board-plugin-rules/types/rules/report/v3.schema.json in
  crumbkit/board at commit dd1a2401c50e985ccf9ce45bd78dd3081849257c (the
  tag v0.1.12). trew
  writes `board.version` as `trew <version>`, which this schema's pattern
  does not accept.

## Why the report schema is pinned at dd1a2401

The copy is the schema that the pinned compliance-site reads: the commit
that `COMPLIANCE_SITE_REV` names in `.github/workflows/ci.yml`
(acbc8f01) holds this file, byte for byte, at
tests/fixtures/board/rules-report-v3.schema.json, and that file is
crumbkit/board's schema at dd1a2401. Newer
crumbkit/board schemas add results that trew never writes, so the copy
follows compliance-site rather than crumbkit/board's main. When
`COMPLIANCE_SITE_REV` moves, the same pull request copies the schema that
the new compliance-site commit reads.

`crates/trew/tests/schemas.rs` keeps the generated files equal to the
types; `SNAPSHOTS=overwrite` rewrites them.
