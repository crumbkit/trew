# 4. trew's own rules are its CI lanes

Status: accepted.

## Decision

trew's standards.toml declares one rule for each CI lane that runs on a
push to main, named after the job: `local/lane`, `local/contract` and
`local/advisories`. CI's `compliance` job runs after those jobs, whatever
their results, and `scripts/compliance-results.sh` turns each job's
result into the rule's result. The job then runs `trew validate` and
`trew report`, and uploads the report as the artifact `compliance`, which
compliance-site's `github-artifact` source reads.

## Why

The lanes already check what trew promises about itself, so the report
shows their results without a second check that could disagree with
them. trew's report then comes from trew's own CI, as a team's would.

## What it rules out

Rules about trew that only a person checks, until one has a `[[review]]`;
and a CI lane on main with no rule, because a lane added to ci.yml also
gets a rule, a name in the script and a place in the job's `needs`.
