# Suites

A suite is a list of cases that the report shows as one result, such as
the jobs of a CI workflow. standards.toml declares it, and a results file
judges each case (ADR 9). trew runs none of them.

```toml
[[suite]]
name = "gates"
groups = ["testing"]
cases = ["lane", "contract"]
```

| Key | Holds |
| --- | --- |
| `name` | The suite's name, a letter or digit followed by letters, digits, `.`, `_` or `-`. |
| `groups` | Each group that counts the suite: a concern group that an adopted index titles, such as `testing`, or a `[[group]]`. A group named twice counts once. |
| `cases` | The id of each case, a word like the name. |

A results file gives each case as an ordinary entry, named
`<suite>/<case>`, without `text`:

```json
{"schema": "trew/results/v1", "rules": [
  {"id": "gates/lane", "result": "pass"},
  {"id": "gates/contract", "result": "not_run", "code": "team::lanes::skipped", "message": "The job was skipped."}
]}
```

trew v0.2.0 and older refuse `[[suite]]` as an unknown key. A repository
that calls trew's compliance.yml moves the workflow's commit to one that
runs v0.3.0 or newer in the pull request that adds its first suite.

## What is refused

Each refusal writes no report and exits with 1.

| Code | When |
| --- | --- |
| `trew::standards::invalid` | The name or a case is not a word, `groups` or `cases` is empty, or a case is listed twice. |
| `trew::standards::duplicate_id` | The name is another suite's, a group's or an adopted standard's, or is `local` or `groups`. |
| `trew::standards::unknown_group` | No adopted index titles the group, and no `[[group]]` declares it. |
| `trew::results::unknown_id` | The results file names a case that the suite does not list. |
| `trew::results::duplicate_id` | A case is given twice, in one file or across files. |
| `trew::results::invalid` | A case has `text`. |

## What the report says

`trew report --out` writes each suite as `/suites/<repository>-<name>`,
such as `/suites/widgets-gates` for `acme/widgets`. `trew report` and
`trew list` print no row for a suite or its cases.

| Cases | `run` | `code` | Counted as | Page state |
| --- | --- | --- | --- | --- |
| Every case passed | `pass` | null | `pass` | current |
| At least one failed | `fail`, with each failed case's name | null | `fail` | failing |
| None failed, and at least one is `not_run` | null | That of the first such case in the suite's order | `no_run` | not readable |
| None failed or is `not_run`, and at least one has no result | null | null | `no_run` | stale |

A failed case's `output` stays out of the report, so no script output is
published.

The run is the one that wrote the report: `finished` is the report's
`generated`, `commit` is the report's commit and `commits_since` is 0.
The run's id ends with the same time, such as
`/suites/widgets-gates/runs/20261206T195245Z`. Outside git, `commit` and
`commits_since` are null and `commits_since_code` is
`trew::suites::no_commit`. `commit` holds at most 40 digits, so the
commit of a SHA-256 repository is abbreviated to them.

Each group in `groups` counts the suite. A failed suite makes the group
`failing`, and one with no run makes it `stale` unless another member
makes it `failing` or `unreadable`.
