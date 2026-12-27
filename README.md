# trew

trew pins things in repositories. A repository declares in
`standards.toml` what it pins: the release of its language and tools, the
gates its CI runs, the shape of a config such as Dependabot's, the most
words a file may hold, and any rule of its own. trew judges the version
pins and word limits itself, reads the results that the repository's
scripts write for every other pin, and writes a compliance report with one
row per pin and its state. [compliance-site](https://github.com/crumbkit/compliance-site)
builds a page from those reports that shows every repository against the
standards it adopts.

A pin is worth most when many repositories share it. Repositories with the
same stack, such as every Rust repository, form a group, and the group
keeps one shared standard: a repository of rules that each member adopts
through an adoption map named in standards.toml. A rule is then worded
once, and a new release of the standard reaches the whole group.
A repository that does not meet a rule of an adopted standard says so in
standards.toml, with its reason, and the compliance page shows it.
A repository pins on its own only what no shared standard covers yet.

trew runs nothing that standards.toml names. A rule's `check` says in
words how the rule is checked, and the repository's script does the
checking.

## Install

```sh
cargo install --locked --git https://github.com/crumbkit/trew --tag v0.10.0 trew-cli
```

## The skill

[crates/trew-cli/skill/SKILL.md](crates/trew-cli/skill/SKILL.md) is trew's
skill for coding agents. It walks an agent through naming a pin, finding
the shared standard of the repository's group, adopting it, recording
where a rule does not fit, and proposing a new shared rule when several
repositories pin the same thing. To give it to an agent, copy the folder
into the agent's skills folder:

    mkdir -p ~/.claude/skills/trew
    cp crates/trew-cli/skill/SKILL.md ~/.claude/skills/trew/

## Use

Write `standards.toml` at the repository's root:

```toml
schema = "trew/standards/v3"       # trew 0.8.0 or newer; v2 before it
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

[[job]]                            # a CI job whose result judges a case
name = "test"
judges = ["gates/test"]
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
trew results from-jobs --needs needs.json > jobs.json   # results from CI jobs
trew report --results results.json --results jobs.json   # one row per rule, failing rows first
trew report --results results.json --results jobs.json --all   # every rule; without --all, text prints 20
trew report --results results.json --results jobs.json --out compliance.json   # also write the report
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

## Usage log

Each run of `trew` appends one line to `usage.jsonl` in trew's folder of
the state directory: `$XDG_STATE_HOME/trew/usage.jsonl` when
`XDG_STATE_HOME` is set, and `~/.local/state/trew/usage.jsonl` otherwise.
A line holds the command, the names of the flags it was given, the exit
and failure codes, how long the run took, how many bytes it printed, the
program that ran trew, such as a coding agent, trew's version, trace ids,
and keyed hashes of the session and of the whole argument list. It never
holds an argument's value, a path, a URL or an error message. The folder
and its files are readable only by your account, and nothing uploads
them. Past 10 MB, the next run keeps the newest 5 MB.

`trew self usage`, `trew self runs list`, `trew self runs export` and
`trew self figures list` read the log back.

`TREW_USAGE_LOG=off` turns the log off, and so does any non-empty value
other than `1`, `on`, `true` or `yes`, in any letter case. trew then
writes no line and creates no folder.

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
- A declared [secrets check](docs/standards-toml/secrets.md) fails its
  rule when a workflow uses a secret that `secrets.toml` does not record,
  or a record lacks a key it asks for.

## In CI

Run the team's scripts, then `trew validate`, then
`trew report --results ... --out compliance.json`, and upload the file as
a build artifact.

To fail a pull request on a failing rule, run
`trew report --results ... --gate` there.

A `[[job]]` names a CI job by its id in the workflow and the rules and
suite cases its result judges. `trew results from-jobs --needs <file>`
reads GitHub Actions' `toJSON(needs)` and prints the results file of
those rules and cases: `success` passes, `failure` fails, and
`cancelled`, `skipped` or `abandoned` is `not_run` with the code
`trew::lanes::<result>`. It exits with 1 when `needs` cannot be read,
is not an object of results or holds more than 16 MiB, holds a job with
no `[[job]]`, lacks a job that a `[[job]]` names, names a job twice or
holds an unknown result. trew's reusable
[compliance.yml](.github/workflows/compliance.yml) runs it when the
caller passes `needs: ${{ toJSON(needs) }}`; its header shows the
caller's job. [jobs.md](docs/standards-toml/jobs.md) lists every
refusal, and `[[job]]` needs trew 0.8.0 or newer.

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
