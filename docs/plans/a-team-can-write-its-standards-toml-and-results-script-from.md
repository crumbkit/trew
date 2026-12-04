# A team can write its standards.toml and results script from a guide, and trew declares and checks its own layout

This is the first plan kept in the repository. The Board change of the
same name points at it and holds the paths and the typed answers.

## Problem

compliance-site and the teams that adopt trew need to write a
standards.toml, and a script that writes a results file, without reading
trew's code. Today docs/standards-toml.md lists every key, but nothing walks
a team from an empty repository to a report, and no example script exists.

This serves the second of Board's jobs: helping people find, document and
use rules and guardrails. A team's standards.toml is where its rules are
written down, and the guide is how a team finds out how to write it.

trew also has no standards.toml of its own, so it does not use the
`[layout]` table it ships, and it has no folder for plans or ADRs.

## Outcome

- `docs/guide.md` walks a team through standards.toml in order: the
  repository and set names, adopting a standard's file, writing a rule and
  its `check` text, recording a review and its maximum age, and declaring
  `[layout]`. It then shows a script that writes `trew/results/v1`, how
  `trew report` turns it into the report, and how CI runs both.
- `examples/results.sh` is the guide's script. It checks two rules with
  plain shell and prints a results document.
- `docs/layout.md` says that plans live in `docs/plans/`, ADRs in
  `docs/adr/`, and a Markdown file that passes `[layout] max_words` becomes
  a folder of the same name with an `index.md`.
- `standards.toml` at the root declares trew's name, its set, that layout
  with `max_words = 1200`, and adopts `rust-standards.toml`. `trew validate`
  checks it.
- `docs/adr/README.md` says what an ADR here holds, so the folder exists.
  At land, each lasting decision in this plan graduates into `docs/adr/` as
  its own ADR, and this file stays as the record of the change.
- DOCS.md links the new docs.

The change edits no library or command-line code.

## Limits

- `max_words` is 1200, so `trew validate` warns about a Markdown file in
  `docs/` past 960 words. The largest file today is
  docs/standards-toml.md at 894 words, so the tree passes before that file
  is split. The signal is the validate warning,
  which the new test turns into a failure for trew's own tree; the next
  step is to make the file a folder with an `index.md`. Once the split
  lands, a later change may lower the limit.
- The guide must stay under 960 words for the same reason. If it passes
  that, it gets child docs under docs/guide/.
- The example script writes only fixed strings, so it needs no JSON
  escaping. A script that copies a tool's output into `output` needs a
  JSON writer such as `jq`; the guide says so.

## Out of scope

- Any change to the library, the command line, the schemas or
  docs/standards-toml.md. If the guide shows an API gap, a separate small
  change fixes it first.
- Writing the ADRs themselves; that happens at land.
- Board code. Board changes only where this change's friction log shows
  a plan in the repository costs more than a plan in the board.

## UX

None. The change adds documentation and an example script; no command's
output changes.

## Data

None. No stored data, schema or report field changes.

## Failure paths

- The script runs outside a repository root: each check fails and the
  document still parses.
- A layout folder is missing: `trew validate` refuses with
  `trew::standards::layout_missing` and exits 1, as it does today. The test
  of trew's own standards.toml fails in CI.
- A doc grows past 960 words: `trew validate` warns, exits 0, and the
  test of trew's own tree fails, naming the file.

## Consumers

- Teams and compliance-site, who read the guide and copy the script.
- trew's CI lane, which runs the new tests.

## Lifecycle

None. Nothing new holds state.

## Order with other changes

Another open change owns docs/standards-toml.md and the library, which
this change does not edit. If it merges first, this change rebases onto it.

## Tests

Each test is written first and seen failing.

- The example script, run in a fixture repository that meets both rules,
  prints a document that `schemas/trew-results-v1.schema.json` admits and
  `trew report` accepts with both rules current. Its twin: the same output
  with a result the schema does not know is refused by the schema.
- In a repository without a licence the script reports the licence rule
  as failing, and the schema admits its output.
- trew's own standards.toml passes `trew validate` with no warning and
  lists the three layout folders. Its twin: the same standards.toml in a
  fixture with a doc past 960 words warns about that doc.
- The guide's standards.toml example passes `trew validate` in a fixture
  that has its layout folders and adopted file. Its twin: without the
  folders it is refused with `trew::standards::layout_missing`.

## What the tests prove

- The guide's script writes a document the results schema and
  `trew report` both accept, and reports a failure as `fail`.
- The guide's standards.toml example is valid as written.
- trew's own tree meets its declared layout and size limit.

## What the tests do not prove

- That a reader can follow the guide without help; a person or an agent
  new to trew has to try it.
- That the script works under shells other than POSIX `sh`.
- That the layout fits repositories other than trew.
