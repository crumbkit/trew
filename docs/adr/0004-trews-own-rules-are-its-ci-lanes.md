# 4. trew's own rules are its CI lanes

Status: accepted; [ADR 5](0005-trews-own-report-carries-its-language-version-rule.md)
supersedes the part that says the report comes from the lanes' results
alone, and [ADR 8](0008-crumbkit-rules-a-lane-checks-take-its-result.md)
the part that gives a lane's result only to its own rule, and
[ADR 15](0015-a-job-that-judges-only-an-adopted-rule-needs-no-rule-of-its-own.md)
the part that gives each lane of ci.yml on main a rule of its own.

## Decision

trew's standards.toml declares one rule for each lane of
.github/workflows/ci.yml that runs on a push to main, named after the job:
`local/lane` and `local/contract`. CI's `compliance` job runs after those
jobs, whatever their results, and `scripts/compliance-results.sh` turns
each job's result into the rule's result. The job then runs
`trew validate` and `trew report`, and uploads the report as the artifact
`compliance`, which compliance-site's `github-artifact` source reads.

ci.yml runs only on pull requests, pushes to main and runs started by
hand. The daily advisory check runs in its own workflow,
.github/workflows/advisories.yml, and so has no rule. compliance-site
reads the newest finished run of ci.yml on main, and when that run has
no artifact, the page shows no report for trew. A scheduled run of
ci.yml would upload no report, so the page would show none from each
morning's run until the next push.

The `compliance` job runs on `!cancelled()`. A push to main cancels the
run of the push before it. With `always()`, the cancelled run would still
build trew and upload a report in which the cancelled lanes read
`not_run`. The newer run checks the same changes and more, and its
report replaces that one, so the cancelled run's report would cost build
time and show nothing new. A lane job whose own result is `cancelled`,
in a run that was not cancelled, still reads `not_run`.

## Why

The lanes already check what trew promises about itself, so the report
shows their results without a second check that could disagree with
them. trew's report then comes from trew's own CI, as a team's would.

## What it rules out

- Rules about trew that only a person checks, until one has a
  `[[review]]`.
- A lane of ci.yml on main with no rule: a lane added to ci.yml also gets
  a rule, a name in the script and a place in the job's `needs`.
- A scheduled trigger in ci.yml. A scheduled check goes in a workflow of
  its own.
