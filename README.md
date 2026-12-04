# trew

trew documents the standards a repository declares in `standards.toml`,
lints it, and turns the results the team's scripts write into a
compliance report. The report is the `rules/report/v3` document
that [compliance-site](https://github.com/crumbkit/compliance-site) builds
its page from.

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
schema = "trew/standards/v1"
repository = "acme/widgets"        # the repository's name on the compliance page
set = "acme/standards"             # the standards set the page compares against

[layout]                           # where plans, ADRs and docs live
plans = "docs/plans"
adrs = "docs/adr"
docs = "docs"
max_words = 1600                   # a bigger file becomes a folder with an index.md

[[adopt]]                          # rules from an adoption map
file = "rust-standards.toml"
# index = "standards/ruby-standards.toml"   # another standard's index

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

[[group]]                          # rules that a results file describes itself
name = "scan"
title = "Secret scan"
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
| 0 | The command did its work. Failing rules print as rows and never change the exit code. |
| 1 | An input was refused, or the report could not be written. The earlier report is unchanged. |
| 2 | The command line was refused. |

Every command takes `--json`.

## Limits

- A results file holds at most 16 MiB. `trew report` warns past 8 MiB;
  the next step is one results file per group.
- A current row warns when its review has 14 days left or is dated after
  today; the next step is a new review.
- `trew validate` warns when a Markdown file in a layout folder passes 80%
  of `max_words`; the next step is a folder of the same name with an
  `index.md`. Size never fails a run.

## In CI

Run the team's scripts, then `trew validate`, which warns about layout
files near `max_words`, then `trew report --results ... --out
compliance.json`, and upload the file as a build artifact.

Exit 0 does not mean the rules pass. To fail the build on failing rules,
read each row's `state`:

```sh
trew report --results results.json --json \
  | jq -e '[.data[] | select(.state == "failing" or .state == "not_readable")] | length == 0'
```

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
