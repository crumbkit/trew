# Architecture

trew is a Cargo workspace of two crates. `crates/trew` is a plain
library, which reads standards.toml and results files and writes the
report; other tools can depend on it. `crates/trew-cli` is the `trew`
command built on it with crumbkit.

## The library

A report goes through four steps, each owned by one module:

1. `standards.rs` reads and lints `standards.toml` and each file it
   adopts into `Standards`: the repository's name, the standards set, the
   adopted files, the rules with every review, the groups, the suites, the
   commit of the standards set and the layout.
   `read` reads standards.toml from disk and `parse` takes its text. Any problem
   stops with a `StandardsError`, whose code is
   `trew::standards::<reason>`. `standards/layout.rs` also measures the
   Markdown files under the layout folders for `trew validate`'s warnings.
2. `results.rs` reads `trew/results/v1` files against `Standards` into
   `Supplied`: each rule's `Outcome` and each file past the warning size.
   `pin.rs`'s `judge_pins` adds the result of each rule a version pin
   judges, `limit.rs`'s `judge_limits` that of each rule with a word limit,
   and a results file that names such a rule is refused.
   `Supplied::add_document` reads one document from bytes, and
   `Found::new` and `Supplied::new` build results a caller already holds.
   Any problem stops with a `ResultsError`, `trew::results::<reason>`.
   `jobs.rs` builds them from GitHub's `needs` instead, refusing with
   `trew::jobs::<reason>`.
3. `judge.rs` gives each rule a `Verdict` on a day: from its result when it
   has one, and otherwise from its newest review, which
   `Rule::newest_review` picks whatever order the reviews come in.
   `suites.rs`'s `judge_suites` gives each suite a `SuiteOutcome` from its
   cases' results.
4. `report/document.rs` writes the `Judged` rules and the `JudgedSuite`s,
   with the `About` of the run (the repository, its git commit and the CI
   run), as `trew/compliance-report/v1`,
   and `write_report` replaces the earlier file in one rename. The JSON
   bytes are the library's report API; it keeps no typed report.

`schemas.rs` generates the JSON Schemas of standards.toml, the index and
the results file from the serde types that read them; `schemas/` holds copies that a
test keeps equal.

## Boundaries

- **Declarations.** `standards/file.rs` parses standards.toml with serde,
  refusing unknown keys, and keeps each value's position so a refusal
  names its line. A path that standards.toml names, an adopted file, an
  index or a layout folder, must resolve under the repository's root, links
  included. `standards/paths.rs` refuses a control or invisible character
  in one, and `characters.rs` escapes those in text output.
  `standards/adoption.rs` reads any standard's adoption map,
  `standards/index.rs` reads the index a repository
  commits for it (ADR 6, ADR 7), and `standards/adopt.rs` joins each
  adopted rule to its concern group, its version pins and its word limit
  from that index. `standards/declared.rs` gives each rule of the index
  that no binding names its result: opted out, not applicable or not
  reported (ADR 11). Of a map's exceptions, trew reads only those that change
  a word limit (ADR 10).
  `standards/set_commit.rs` takes the commit of the set
  `crumbkit/standards` from the indexes (ADR 9). trew names no standard,
  no concern group and no pin file of its own.
- **Pins.** `pin.rs` reads a `[[pin]]` entry, from an index or a
  `[[group]]`, into a `Pin`, and `judge_pins` judges each pinned rule
  against the repository's files into a result, which `trew report` adds
  to the results files' before `judge.rs` runs. `pin/release.rs` matches a
  release's shape.
- **Limits.** `limit.rs` reads a `[[limit]]` entry, from an index or a
  `[[group]]`, into a `Limit`, and `judge_limits` counts the words of the
  files that `git.rs` lists. The result carries each file's count as
  `Counted`, in `limit/counted.rs`, which `judge.rs` passes on to the
  report and the rows.
- **Processes.** `git.rs` is the one module that starts a process: git,
  with arguments it writes itself, through crumbkit-process, in a process
  group of its own with a 30-second deadline. Its doc comment states how
  it runs, ends and how much output it keeps.
- **Files.** `files.rs` is the one module that reads or writes a file.
- **Time and environment.** `crumbkit_clock` reads the clock. The
  library reads no environment variable. `crates/trew-cli/src/main.rs`
  reads the directory, the time and the environment once and passes
  them down as an `Environment`.

## The command line

`crates/trew-cli/src/lib.rs` declares the commands and the tool record,
`commands.rs` runs `validate`, `list` and `report` and `from_jobs.rs`
runs `results from-jobs`, each returning crumbkit documents, `rows.rs` turns judged rules into the rows `trew report`
prints, `rows/limit.rs` gives a row its `limit` field from `Counted`, which
`--json` prints with every other field of the row, `failure.rs` turns every error into a `CliError` with a code and a
recovery, and `codes.rs` declares the codes. Every refusal exits with 1.
With `--gate`, a failing or unreadable row makes the exit code 1, and
otherwise no row changes it. A note counts the rows that are not current by
state, and a current row warns when its review ends soon or
is dated after today. The rows stay in the command line, because they
are its text; the library's `Verdict` already sorts worst first.

## The report

`trew/compliance-report/v1` is Board's `rules/report/v3`, the document Board's
rules plugin writes, with three more results, three more fields for each
rule (ADR 11) and each adopted standard's version (ADR 14);
compliance-site reads only part of it.
`report/document.rs` fills that part:
the repository and its commit, `board.version` as `trew <version>`,
`board.rules_from` and `board.rules_commit` as the standards set and its
commit, each rule with its `result`, `code` and groups, each group with
its seventeen counts and its suites' three, and each suite with its run,
which `report/document/suites.rs` writes. It leaves drift and `refused`
empty. For a rule with a word limit, `report/document/budget.rs` fills `checker`
and the counted files, which puts it in the page's measured section. Any
other rule's `checker: null` puts it in the written section.
`crates/trew-cli/tests/compliance_site.rs` builds a page from the report
with the compliance-site release that CI pins.
