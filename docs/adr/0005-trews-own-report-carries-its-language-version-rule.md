# 5. trew's own report carries its language-version rule

Status: accepted. Its language-version script is superseded by
[ADR 7](0007-trew-names-no-standard-and-judges-declared-version-pins.md).

## Decision

trew's rust-standards.toml binds `rust-standards/BASE-58` to
rust-toolchain.toml. CI's `compliance` job, besides the lane results of
[ADR 4](0004-trews-own-rules-are-its-ci-lanes.md), runs
`sh scripts/language-version.sh rust-standards/BASE-58` from the checkout
and writes its output to a second results file. `trew report` reads both
files, so the uploaded report holds `local/lane`, `local/contract` and
`rust-standards/BASE-58`, and the compliance page's Language version row
reads trew's pin.

The job builds trew from the commit under test, as before. It does not
call the reusable workflow .github/workflows/compliance.yml, which
downloads a released trew.

crates/trew-cli/tests/cli/ci_results.rs checks the job's wiring: the
language version step judges exactly the bound language rules, it and the
results step start before the report step and write different files, the
report step's `trew report` passes both files, and none of these steps
sets `if` or `working-directory`.

## Why

Each crumbkit repository on the compliance page reports its
language-version rule with the same script, so trew's column in that row
is read the same way as the others. A lane's result says only whether a
job passed; the script reads the pin itself.

## What it changes in ADR 4

ADR 4's report came from the lanes' results alone. The report now also
holds each language-version rule the adoption map binds, judged by
scripts/language-version.sh. The rest of ADR 4 stands: each lane of
ci.yml on main has a rule, ci.yml has no scheduled trigger, and a rule
that only a person checks needs a `[[review]]`.

## What it rules out

- A language-version rule bound in rust-standards.toml that the
  `compliance` job does not judge, or judges without passing its results
  file to `trew report`.
- A language version step that runs after the report step or writes the
  file the results step writes.
