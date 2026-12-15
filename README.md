# trew

trew documents the standards a repository declares in `standards.toml`,
lints it, and turns the results its scripts write into a
compliance report. The report is the `trew/compliance-report/v1` document
that [compliance-site](https://github.com/crumbkit/compliance-site) 0.3
builds its page from.

trew runs nothing that standards.toml names. A rule's `check` says in
words how the rule is checked; the team's script does the checking and
records its findings in a results file.

## Install

```sh
cargo install --locked --git https://github.com/crumbkit/trew trew-cli
```

## Use

Write `standards.toml` at the repository's root:

```toml
schema = "trew/standards/v2"
repository = "acme/widgets"        # its name on the compliance page
set = "acme/standards"             # the standards set the page compares against

[layout]                           # where plans, ADRs and docs live
plans = "docs/plans"
adrs = "docs/adr"
docs = "docs"
max_words = 1600                   # words before a file is split

[[adopt]]                          # rules from an adoption map
file = "acme-standards.toml"
index = "standards/acme-standards.toml"   # its groups, pins and limits

[[rule]]
id = "readme"
text = "The README says how to run the tests."
check = "scripts/check-readme, which writes results.json"

[[rule]]
id = "threat-model"
text = "The threat model is reviewed."
check = "a person reads docs/threat-model.md"
max_age_days = 180

[[review]]
rule = "local/threat-model"
by = "a.person"
on = 2026-11-30

[[group]]                          # rules a results file describes
name = "scan"
title = "Secret scan"

[[suite]]                          # cases reported as one result
name = "gates"
groups = ["scan"]
cases = ["lint", "test"]
```

A script writes what it found as `trew/results/v1`:

```json
{"schema": "trew/results/v1", "rules": [
  {"id": "local/readme", "result": "pass"},
  {"id": "scan/secrets", "text": "No secret is committed.", "result": "fail", "output": "a key in .env"}
]}
```

Then run trew:

```sh
trew validate                                  # lint standards.toml
trew list                                      # each rule and how it is checked
trew report --results results.json             # one row per rule, failing rows first
trew report --results results.json --out compliance.json   # also write the report
```

A result of `pass` is `within` in the report, `fail` is `over` and
`not_run` is `unreadable`. A rule that no results file names takes its
newest review: `within` while the review is in date, `stale` once it is
older than `max_age_days` (90 unless set), and `no_run` when nobody has
reviewed it.

| Exit | Meaning |
| --- | --- |
| 0 | The command did its work. Without `--gate`, failing rules never change the exit code. |
| 1 | An input was refused or the report could not be written, and the earlier report is unchanged. Or `trew report --gate` found a `failing` or `not_readable` rule. |
| 2 | The command line was refused. |

Every command takes `--json`.

## Limits

- A results file holds at most 16 MiB. `trew report` warns past 8 MiB;
  the next step is one results file per group.
- A current row warns when its review has 14 days left or is dated after
  today; the next step is a new review.
- `trew validate` warns when a Markdown file in a layout folder passes 80%
  of `max_words`; the next step is a folder of the same name with an
  `index.md`. These sizes never fail a run.
- A declared [word limit](docs/standards-toml/limits.md) fails its rule.
- A declared [Dependabot check](docs/standards-toml/dependabot.md) fails
  its rule when `.github/dependabot.yml` lacks an entry or a key it asks
  for.

## In CI

Run the team's scripts, then `trew validate`, then
`trew report --results ... --out compliance.json`, and upload the file as
a build artifact.

To fail a pull request on a failing rule, run
`trew report --results ... --gate` there.

compliance-site's config names the workflow, the artifact and the branch
it fetches the report from. The report's `repository` and `set` must
equal the repository's name and the `imposed.from` of that config.

## More

[docs/standards-toml.md](docs/standards-toml.md) describes every key of
standards.toml and the results file,
[schemas/](schemas/) holds their JSON Schemas, and
[crates/trew-cli/docs/commands.md](crates/trew-cli/docs/commands.md)
lists every command and flag.

## Licence

trew is licensed under either of the [Apache License 2.0](LICENSE-APACHE)
or the [MIT licence](LICENSE-MIT), at your option.
