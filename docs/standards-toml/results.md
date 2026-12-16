# Results files

A team's script writes what it found as `trew/results/v1`, whose JSON
Schema is `schemas/trew-results-v1.schema.json`:

```json
{"schema": "trew/results/v1", "rules": [
  {"id": "local/readme", "result": "pass"},
  {"id": "local/lints", "result": "fail", "output": "error: unused import"},
  {"id": "local/benches", "result": "not_run", "code": "team::benches::timeout", "message": "it ran too long"},
  {"id": "scan/secrets", "text": "No secret is committed.", "result": "pass"}
]}
```

`id` is a declared rule's full name, or a rule of a `[[group]]`, which
also gives its `text`, or `<suite>/<case>` for a case of a
[`[[suite]]`](suites.md). `result` is `pass`, `fail` or `not_run`. Only
`fail` takes `output`, and only `not_run` takes `code` and `message`. A
`text`, `output`, `code` or `message` that is `null` or blank, holding
only spaces, tabs and line breaks, counts as absent, so a script may
write every field for every entry and leave the ones it does not need
empty.

`trew report` refuses the file, writes no report and exits with 1 when
it holds more than 16 MiB (`trew::results::too_large`), is not such a
document or gives a field its result does not take
(`trew::results::invalid`), names a rule that is neither declared nor
in a group or a case that its suite does not list
(`trew::results::unknown_id`), or gives one rule or case twice, in
one file or across files (`trew::results::duplicate_id`). It warns
about a file past 8 MiB.

## What the report says

| Source | `result` in the report | Page state |
| --- | --- | --- |
| `pass`, or a review in date | `within` | current |
| `fail` | `over` | failing |
| `not_run` | `unreadable`, with its `code` | not readable |
| A review older than `max_age_days` | `stale` | stale |
| No result and no review | `no_run` | stale |

A version [pin](pins.md) or a word [limit](limits.md) gives its rule a
result in the same way, and a results file that also gives that rule is
refused with `trew::results::duplicate_id`. A rule with a word limit also
carries `checker`, `used`, `max`, `files` and `over`.

A result wins over a review. The report has one group for each adopted
standard, one for each `[[group]]` and one named `local`, in that order.
Rule ids are `/rules/<group>/<id>`.

In its text output, trew shows a control or invisible character of a path
or of the text that a row prints as a code, such as `\n` or `\u{200b}`.
`output` keeps its lines, each under its row. `--json` and the report hold
every value as it is.
