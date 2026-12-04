# A team can write its standards.toml and results script from a guide, and trew declares and checks its own layout

This is the first plan kept in the repository. The Board change of the
same name holds a full copy of this text, because Board's gates read only
the record.

## Problem

compliance-site and the teams that adopt trew need to write a
standards.toml, and a script that writes a results file, without reading
trew's code. docs/standards-toml.md lists every key, but nothing walks a
team from an empty repository to a report, and no example script exists.

trew also has no standards.toml of its own, so it does not use the
`[layout]` table it ships, and it has no folder for plans or ADRs.

## Outcome

- `docs/guide.md` walks a team through standards.toml in order: the
  repository and set names, adopting a standard's file, writing a rule and
  its `check` text, recording a review and its maximum age, and declaring
  `[layout]`. It then shows a script that writes `trew/results/v1`, how
  `trew report` turns it into the report, and how CI runs both.
- `examples/results.sh` is the guide's script. It checks two rules with
  plain shell.
- `docs/layout.md` says that plans live in `docs/plans/`, ADRs in
  `docs/adr/`, and when a Markdown file near `[layout] max_words` is split.
- `standards.toml` at the root declares trew's name, its set, that layout
  with `max_words = 1200`, and adopts `rust-standards.toml`. `trew validate`
  checks it.
- `docs/adr/` holds a README and this change's ADRs.
- DOCS.md links the new docs.

The change edits no library or command-line code.

## Lasting decisions

- [ADR 1](../adr/0001-plans-live-in-docs-plans.md): plans live in
  docs/plans/ and stay after land.
- [ADR 2](../adr/0002-adrs-are-numbered-and-never-rewritten.md): ADRs are
  numbered, written by the change that makes the decision, and never
  rewritten.
- [ADR 3](../adr/0003-docs-stay-under-max-words.md): docs stay under
  `max_words = 1200`; a doc near it becomes a folder, and a plan is trimmed
  or continued in a new plan file.

## Limits

- `trew validate` warns about a Markdown file in `docs/` past 960 words,
  and the new test fails on that warning. docs/guide.md is largest, at 921
  words; when it fails, docs/guide.md becomes docs/guide/index.md.
- docs/guide.md and docs/standards-toml.md (894 words) pass 800 words, the
  budget for `docs/<a>.md` once the docs-node-ceiling rule gains per-level
  budgets in the doc-tree checker step. That signals splitting both.
- The example script writes only fixed strings, so it needs no JSON
  escaping; the guide says to use a JSON writer such as `jq` otherwise.

## Out of scope

- Any change to the library, the command line, the schemas or
  docs/standards-toml.md. If the guide shows an API gap, a separate change
  fixes it first.
- Board code.

## UX

None.

## Data

None. No stored data or schema changes.

## Failure paths

- The script runs outside a repository root: each check fails and the
  document parses.
- A layout folder is missing: `trew validate` refuses with
  `trew::standards::layout_missing` and exits 1, and the test of trew's
  own standards.toml fails in CI.
- A doc grows past 960 words: `trew validate` warns and exits 0, and the
  test of trew's own tree fails, naming the file.

## Consumers

- Teams and compliance-site, who read the guide and copy the script.
- trew's CI lane, which runs the new tests.

## Lifecycle

None. Nothing new holds state.

## Order with other changes

Another open change owns docs/standards-toml.md and the library. If it
merges first, this change rebases onto it.

## Tests

Each test is written first and seen failing. Fixtures are built from the
guide's standards.toml example and adoption map.

- The example script, run where both rules hold, prints a document that
  `schemas/trew-results-v1.schema.json` admits and `trew report` accepts
  with both rules current. Its twin: a result the schema does not know is
  refused by the schema.
- Without a licence, and without a README, the script reports that rule
  as failing, and the schema admits its output.
- trew's own standards.toml passes `trew validate` with no warning and
  lists the three layout folders. Its twin: a doc past 960 words warns.
- The guide's example validates with its layout folders and adoption map.
  Its twins: without the folders it is refused with
  `trew::standards::layout_missing`, without the map with
  `trew::standards::adopted_missing`, and without `[[adopt]]` it validates
  with no map.

## What the tests prove

- The guide's script writes a document the results schema and
  `trew report` both accept, and reports a failure as `fail`.
- The guide's examples are valid as written.
- trew's own tree meets its declared layout and size limit.

## What the tests do not prove

- That a newcomer can follow the guide without help.
- That the script works under shells other than POSIX `sh`.
- That the layout fits repositories other than trew.
