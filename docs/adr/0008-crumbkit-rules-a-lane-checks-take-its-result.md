# 8. Adopted crumbkit rules that a lane checks take its result

Status: accepted. It supersedes the part of
[ADR 4](0004-trews-own-rules-are-its-ci-lanes.md) that gives a lane job's
result only to the lane's own rule, `local/<lane>`.

## Decision

trew adopts crumbkit's standard in crumbkit-standards.toml. Each adopted
crumbkit rule whose whole check runs in the `lane` job of
.github/workflows/ci.yml takes that job's result:
`scripts/compliance-results.sh` writes a `crumbkit/<id>` entry for it
after the lanes, mapped as ADR 4 maps a lane's result. These rules are
KIT-2, KIT-4, KIT-5, KIT-6, KIT-7, KIT-DUR-1, KIT-DUR-2 and KIT-PROC-1,
which the lane's Clippy and tests check.

A rule that no lane checks in full keeps a dated `[[review]]` in
standards.toml. These rules are KIT-1, which also asks that flightdeck
loads trew, and KIT-3, which asks for a review of each new failure
code's area. A rule has either a review or a lane's result, never both,
and no `local/` rule has a review.

## Why

A review keeps a rule current for 90 days whatever CI finds, so a
failing lane would leave the rules it checks current. Taking the lane's
result shows a failing check as a failing rule on the next run on main,
and needs no second check that could disagree with the lane. A rule no
lane checks in full has no result to take, so only a person can judge
it, and the review's date shows when that judgement goes stale.

## What it rules out

- A review for a rule whose whole check runs in a lane.
- A crumbkit rule that a lane checks but the script leaves out: one moved
  into a lane's check gets a name in the script's `lane_rules` and loses
  its review in the same change.

## Later rules

crumbkit 0.6.16 added KIT-8 and KIT-USE-2, which the `lane` job's tests
check, so the script names them in `lane_rules`. It also added KIT-USE-1,
whose check is partly a review of `main`, so it has a dated review.
