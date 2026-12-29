# Writing a standards.toml: results and the report

This part of the [guide](index.md) writes the results of the example's
rules, turns them into the report and runs both in CI.

## 6. Write the results with a script

A script checks the rules and prints a `trew/results/v1` document, which
`schemas/trew-results-v1.schema.json` describes. Each entry gives a rule's
full name and its `result`: `pass`, `fail` with an optional `output`, or
`not_run` with a `code` and a `message` when the check could not run.
The `code` is a failure code of three segments, such as
`team::scans::timeout`; trew refuses any other.

[examples/results.sh](../../examples/results.sh) checks the two scripted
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
[suites.md](../standards-toml/suites.md) shows how to report several results
as one suite.

## 7. Turn the results into the report

```sh
trew report --results results.json
trew report --results results.json --out compliance.json
```

The first prints a line that counts the rules in each state, then each
rule that needs attention, failing rows first: at most 17 of them, also
with a typed `--limit 1000`, which trew reads as the default. `--all`
prints every rule. The second also writes the report the compliance page
reads. A `pass` is current on the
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

A rule that a CI job checks needs no script. [jobs.md](jobs.md) shows
how `trew results from-jobs` turns the job's result into the rule's.
