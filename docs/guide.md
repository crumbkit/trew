# Writing a standards.toml

This guide takes a team from an empty repository to a compliance report.
It shows each part of standards.toml once; [standards-toml.md](standards-toml.md)
lists every key and every refusal.

trew never runs what standards.toml names. The file says which rules the
repository keeps and how each is checked. The team's own script does the
checking and writes a results file, and `trew report` turns that file into
the report.

The sections below explain this file, which uses every part:

```toml
schema = "trew/standards/v2"
repository = "acme/widgets"
set = "acme/standards"

[[adopt]]
file = "acme-standards.toml"
index = "standards/acme-standards.toml"

[[rule]]
id = "readme"
text = "The README says how to run the tests."
check = "examples/results.sh"

[[rule]]
id = "licence"
text = "The repository has a licence."
check = "examples/results.sh"

[[rule]]
id = "threat-model"
text = "The threat model is reviewed."
check = "a person reads docs/threat-model.md"
max_age_days = 180

[[review]]
rule = "local/threat-model"
by = "a.person"
on = 2026-11-30

[layout]
plans = "docs/plans"
adrs = "docs/adr"
docs = "docs"
max_words = 1200
```

## 1. Name the repository and its set

`repository` is the repository's name on the compliance page. `set` is
the standards set the page compares it against. Both must equal the names
in the compliance page's config.

## 2. Adopt a standard's file

A shared standard gives each repository an adoption map: a file that says
which of the standard's rules apply and which files meet each one.
`[[adopt]]` names that file. The smallest map that validates is one line:

```toml
schema = "acme-standards/adoption/v1"
```

Each rule that the map binds becomes one rule in trew, such as
`acme-standards/BASE-50`, even if several `[[binding]]` entries name it.
`index` names the standard's committed index,
which gives each rule's concern group and the pins and limits trew judges;
[concern-groups.md](standards-toml/concern-groups.md#the-committed-index)
says how to write it. The smallest index names the standard and its
commits:

```toml
schema = "trew/index/v3"
standard = "acme-standards"
source = "acme/acme-standards"
commit = "1111111111111111111111111111111111111111"
groups_commit = "2222222222222222222222222222222222222222"
```

A map with no `index` is read with a warning. A team that adopts no
standard drops `[[adopt]]`.

## 3. Write a rule and its check

Each `[[rule]]` is a rule of the repository's own. Its full name is
`local/<id>`. `text` says what must hold, in a sentence a newcomer can
judge. `check` says how it is checked, as words: a script's path, a
command, or a person reading a file. trew prints `check` in `trew list`
and never runs it.

## 4. Record a review and its maximum age

Some rules are checked by a person, such as reading a threat model. Record
each review as a `[[review]]` with the rule's full name, who reviewed it
and the day. The review keeps the rule current for `max_age_days`, 90
unless the rule or the review sets it. When the review is older, the rule
is `stale` on the page.

The signal that a review is due is a row that warns with 14 days left.
The next step is a new review and a new `[[review]]` entry; keep the old
ones, because trew uses the newest.

## 5. Declare where plans, ADRs and docs live

`[layout]` names the folders of plans, architecture decision records and
docs, and `max_words`, the size at which a Markdown file there becomes a
folder of the same name with an `index.md`. Each folder must exist, or
`trew validate` refuses the file. Git keeps no empty folder, so put a
file, such as a `README.md`, in each one, or a fresh checkout in CI
fails. `trew validate` warns about a file past 80% of `max_words`; size
never fails a run. trew's own layout is in [layout.md](layout.md).

Check the whole file with:

```sh
trew validate
trew list
```

## 6. Write the results with a script

A script checks the rules and prints a `trew/results/v1` document, which
`schemas/trew-results-v1.schema.json` describes. Each entry gives a rule's
full name and its `result`: `pass`, `fail` with an optional `output`, or
`not_run` with a `code` and a `message` when the check could not run.
The `code` is a failure code of three segments, such as
`team::scans::timeout`; trew refuses any other.

[examples/results.sh](../examples/results.sh) checks the two scripted
rules above with `grep` and a file test:

```sh
sh examples/results.sh > results.json
```

```json
{
  "schema": "trew/results/v1",
  "rules": [
    {"id": "local/readme", "result": "pass"},
    {"id": "local/licence", "result": "fail", "output": "the repository's root has no LICENSE file"}
  ]
}
```

The example prints only fixed strings. A script that copies a tool's
output into `output` must escape it as JSON, so write the document with
`jq` or the language the team already uses. A rule the results file names
must be declared in standards.toml, or come from a `[[group]]`; anything
else is refused. A result for a `[[group]]` rule must carry `text`. One
rule appears once across all the results files.
[suites.md](standards-toml/suites.md) shows how to report several results
as one suite.

## 7. Turn the results into the report

```sh
trew report --results results.json
trew report --results results.json --out compliance.json
```

The first prints one row per rule, failing rows first. The second also
writes the report the compliance page reads. A `pass` is current on the
page, a `fail` is failing, a `not_run` is not readable, and a rule with no
result takes its newest review. A rule with neither shows as stale.

`trew report` refuses a results file over 16 MiB and warns past 8 MiB. The
next step at that warning is one results file per group, each passed with
its own `--results`.

## 8. Run it in CI

Run the script, then `trew validate`, then
`trew report --results results.json --out compliance.json`, and upload
`compliance.json` as a build artifact. To fail a pull request on a failing
rule, run `trew report --results results.json --gate` there.
