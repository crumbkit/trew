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

- `standards.toml` declares two rules, one per lane of ci.yml that runs
  on a push to main: `local/lane` and `local/contract`.
- `scripts/compliance-results.sh` takes each lane job's result, such as
  `lane=success`, and prints a `trew/results/v1` document: `success` is
  `pass`, `failure` is `fail`, `cancelled` and `skipped` are `not_run`
  with a `trew::lanes::<result>` code. It refuses, with exit 2 and
  nothing on standard output, an unknown lane, an unknown result, or a
  missing or repeated lane. It ignores any `result_<lane>` variable in
  its environment.
- ci.yml runs only on pull requests, pushes to main and runs started by
  hand. The daily advisory check, with its schedule, moves to
  `.github/workflows/advisories.yml`, which also runs on each push to
  main and by hand.
- A `compliance` job in `.github/workflows/ci.yml` runs after `lane` and
  `contract` with `if: !cancelled()`, on a push to main or a run started
  by hand on main. It runs the script, `trew validate` and
  `trew report --results results.json --out compliance.json`, and uploads
  the artifact `compliance` holding that one file. It has only
  `contents: read`, and passes job results through `env`, never `${{ }}`
  inside `run:`.
- The `lanes` decision in `rust-standards.toml` gains a Lane line for
  `compliance`, and its `advisories` line names advisories.yml (BASE-25).
  The comment above the decision says this change made both edits after
  the owner accepted it.

## Lasting decisions

- [ADR 4](../adr/0004-trews-own-rules-are-its-ci-lanes.md): trew's own
  rules are its CI lanes, judged from each job's result on main.

## Limits

- The artifact expires after GitHub's default 90 days. Signal:
  `compliance-site fetch` reports no artifact for crumbkit/trew. Next
  step: run `gh workflow run ci.yml --ref main` in crumbkit/trew.
- A lane added to ci.yml has no rule until someone adds one. Signal: the
  `lanes` decision lists a lane that `trew list` does not. Next step: add
  the rule, the job to `needs`, the name to the script's list, an env
  line `NAME: ${{ needs.<lane>.result }}` and the argument
  `"<lane>=$NAME"` to the results step, and the name to `LANES` in
  crates/trew-cli/tests/cli/ci_results.rs.
- A failed lane still uploads a report, which shows `failing`; a failed
  `trew validate` uploads nothing. Signal: the crumbkit/trew column reads
  `no_report` and names the newest run. Next step: fix standards.toml.
- compliance-site shows no report for trew whenever the newest finished
  run of ci.yml on main has no artifact. A scheduled run would be such a
  run, so ci.yml has no schedule, and a scheduled check goes in a
  workflow of its own (ADR 4). Signal: a `schedule` key in ci.yml's `on`,
  which the workflow test refuses. Next step: move the schedule to its
  own workflow.
- A push to main cancels the previous push's run, which then uploads no
  report. Signal: until the newer run finishes, a fetch reads the column
  as `no_report`. Next step: none; the newer run's report replaces it.
  A run cancelled with no newer run behind it, such as one a person
  cancels by hand, leaves the column reading `no_report` until the next
  push. Signal: the column reads `no_report` and names a cancelled newest
  run while no newer run of ci.yml on main is in progress. Next step: run
  `gh workflow run ci.yml --ref main` in crumbkit/trew.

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
  `failing` and `not readable` for success, failure, cancelled and
  skipped.
- Twins: an unknown lane, an unknown result, a missing lane and a
  repeated lane each exit 2 with nothing on standard output.
- `trew list` on trew's own tree names exactly the script's two lanes,
  and the `compliance` job's `needs` in ci.yml names the same lanes.
- A `result_<lane>` in the script's environment neither counts as a
  repeat nor stands in for a missing lane.
- ci.yml's `on` names only `pull_request`, `push` and
  `workflow_dispatch`, and advisories.yml's names `push`, `schedule` and
  `workflow_dispatch`.

## What the tests prove

- The script's output is a results file trew accepts, for every result
  GitHub reports.
- The script, standards.toml and the `compliance` job's `needs` name the
  same lanes.
- ci.yml has no scheduled run that would upload no report.

## What the tests do not prove

- That the workflow job runs and uploads on GitHub; the first push to
  main shows that.
- That compliance-site fetches the artifact; the compliance-site run
  after merge shows that.
