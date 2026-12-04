# Changelog

## Unreleased

- trew reads a standard it does not ship. An `[[adopt]]` entry names the
  standard's index, committed in the repository, in `index`; the map's
  `schema` is `<standard>/adoption/v1`, and each bound rule joins the
  concern group the index names (ADR 6). `scripts/write-index` prints an
  index from clones of the standard and of crumbkit/standards, and
  `scripts/refresh-standards` writes the built-in indexes with it. trew
  refuses a missing index (`trew::standards::index_missing`), a malformed
  one (`index_invalid`), one of another standard or a second index of
  one standard (`index_mismatch`) and an index on or of a built-in
  standard (`index_built_in`), and warns about
  a rule whose concern group it does not know
  (`trew::standards::unknown_concern`).
  `schemas/trew-index-v1.schema.json` describes the index.
- trew's own report on main also holds `rust-standards/BASE-58`, which
  rust-standards.toml binds to rust-toolchain.toml: CI's `compliance` job
  runs `scripts/language-version.sh` from the checkout and passes its
  results file to `trew report` beside the lanes' results (ADR 5).

## 0.1.0

- Each `v*` tag publishes a GitHub release with a Linux x86_64 `trew`
  binary, built with `cargo auditable`, and its SHA-256.
- The reusable workflow `.github/workflows/compliance.yml` downloads that
  release, checks its SHA-256, judges the language-version rules its
  caller names with `scripts/language-version.sh`, runs `trew validate`
  and `trew report` with the results files in every folder of the
  artifact its caller names, and uploads the report as the artifact
  `compliance`.
- `scripts/language-version.sh` checks that a repository pins an exact
  language release: `rust-standards/BASE-58`,
  `typescript-standards/BASE-35`, `swift-standards/BASE-44`,
  `language-version/rust-version` and `language-version/go-version`.
  A rule reads its pin in the folder named after `=`, such as
  `typescript-standards/BASE-35=ui`, or at the root. Go passes on an
  exact `toolchain` line, or on an exact `go` line when go.mod has no
  toolchain line.
- trew's own standards.toml compares against the shared set
  `crumbkit/standards`.

- An adopted rule joins the concern group its standard names, such as
  Language version for `rust-standards/BASE-58`: its `groups` in the
  report names its standard, then `/rules/groups/language-version`, and
  the report lists each concern group that holds a rule, titled from
  crumbkit/standards' shared list. A `[[group]]` named with a shared id
  is that concern group, so the rules a results file supplies share its
  row. trew embeds the shared list and an index of each standard, which
  `scripts/refresh-standards` writes from named commits.
- `trew validate` and `trew report` warn about an adopted rule missing
  from trew's index of its standard (`trew::standards::not_indexed`),
  naming the index's commit, and about a `[[group]]` that gives a shared
  concern group another title (`trew::standards::group_title`).
  `trew validate --json` lists them in `group_warnings`.
- trew reads swift-standards adoption maps (`swift-standards/adoption/v1`).
- `trew validate` lints standards.toml (`trew/standards/v1`): its shape,
  that each adopted file exists inside the repository, that each review
  names a declared rule, and that each `[layout]` folder exists. It warns
  about a layout file past 80% of `max_words`.
- `trew list` prints each declared rule and how it is checked.
- `trew report --results <file> [--out <file>]` reads `trew/results/v1`
  files, prints one row per rule with failing rows first, and writes the
  `rules/report/v3` document that compliance-site builds its page from. A
  rule with no result takes its newest review, which goes stale after
  `max_age_days` (at most 3650). A row warns when its review is dated
  after today, and a note counts the rules that are not current by state.
- standards.toml declares `[layout]` and `[[group]]`, and `schemas/` holds
  the JSON Schemas of standards.toml, the results file and the report.
- The `trew` library reads standards.toml and results files and writes the
  report; the command line is the `trew-cli` crate. A caller can parse
  standards.toml from text, read a results document from bytes, build
  results in memory, and read every review of a rule and the adopted files.
- docs/guide.md walks a team through writing standards.toml and a script
  that writes results, with `examples/results.sh` as that script.
- trew declares its own standards.toml, whose `[layout]` keeps plans in
  docs/plans/ and ADRs in docs/adr/, as docs/layout.md describes. Its
  first three ADRs record where plans live, how ADRs are kept, and the
  docs size limit.
- trew's standards.toml declares one rule for each CI lane on main, and
  CI's `compliance` job uploads trew's own report as the artifact
  `compliance` on each push to main, written from the lanes' results by
  scripts/compliance-results.sh (ADR 4). The daily advisory check runs in
  its own workflow, advisories.yml, so that no scheduled run of ci.yml
  hides the report.
