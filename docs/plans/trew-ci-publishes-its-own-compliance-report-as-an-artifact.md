# trew CI publishes its own compliance report as an artifact

The Board change of the same name holds a copy of this text.

## Problem

The owner's queue holds an item to show trew's own report on
compliance-site. compliance-site's `github-artifact` source reads the
newest finished non-pull-request run of a workflow that holds an
unexpired artifact with one file. No trew run uploads a report, and
trew's standards.toml declares no rule, so a page built from trew today
has no rows. This serves Board job 2, rules and guardrails: trew's rules
about itself become visible on a page.

## Outcome

- `standards.toml` declares three rules, one per CI lane that runs on
  main: `local/lane`, `local/contract` and `local/advisories`.
- `scripts/compliance-results.sh` takes each lane job's result, such as
  `lane=success`, and prints a `trew/results/v1` document: `success` is
  `pass`, `failure` is `fail`, `cancelled` and `skipped` are `not_run`
  with a `trew::lanes::<result>` code. It refuses, with exit 2 and
  nothing on standard output, an unknown lane, an unknown result, or a
  missing or repeated lane.
- A `compliance` job in `.github/workflows/ci.yml` runs after `lane`,
  `contract` and `advisories` with `if: always()`, on a push to main or a
  run started by hand on main. It runs the script, `trew validate` and
  `trew report --results results.json --out compliance.json`, and uploads
  the artifact `compliance` holding that one file. It has only
  `contents: read`, and passes job results through `env`, never `${{ }}`
  inside `run:`.
- The `lanes` decision in `rust-standards.toml` gains a Lane line for
  `compliance` (BASE-25).

## Lasting decisions

- [ADR 4](../adr/0004-trews-own-rules-are-its-ci-lanes.md): trew's own
  rules are its CI lanes, judged from each job's result on main.

## Limits

- The artifact expires after GitHub's default 90 days. Signal:
  `compliance-site fetch` reports no artifact for crumbkit/trew. Next
  step: run `gh workflow run ci.yml --ref main` in crumbkit/trew.
- A lane added to ci.yml has no rule until someone adds one. Signal: the
  `lanes` decision lists a lane that `trew list` does not. Next step: add
  the rule, the job to `needs` and the name to the script's list.
- A failed lane still uploads a report, which shows `failing`; a failed
  `trew validate` uploads nothing. Signal: the newest run has no
  `compliance` artifact and the page shows the older one, then stale
  after the config's `stale_after_days`. Next step: fix standards.toml.

## Out of scope

The compliance config, which lives outside this repository, and any
library or command-line change.

## UX

None.

## Data

None. No stored data or schema changes.

## Lifecycle

None. Nothing new holds state.

## Order with other changes

Dependabot PR #3 bumps an action pin in ci.yml. Whichever merges second
rebases; the edits touch different lines.

## Tests

Written first and seen failing.

- The script, given every lane's result, prints a document the results
  schema admits, and `trew report` on trew's own tree reads `current`,
  `failing` and `not readable` for success, failure and cancelled.
- Twins: an unknown lane, an unknown result, a missing lane and a
  repeated lane each exit 2 with nothing on standard output.
- `trew list` on trew's own tree names exactly the script's three lanes.

## What the tests prove

- The script's output is a results file trew accepts, for every result
  GitHub reports.
- The script and standards.toml name the same lanes.

## What the tests do not prove

- That the workflow job runs and uploads on GitHub; the first push to
  main shows that.
- That compliance-site fetches the artifact; the compliance-site run
  after merge shows that.
