# standards.toml v1

trew reads `standards.toml` at the repository's root and runs nothing it
names. An unknown key, a wrong value or a broken reference refuses the
file with its line and a code, and `trew` exits with 1. `schemas/trew-standards-v1.schema.json` is the
file's JSON Schema.

## Top level

| Key | Holds |
| --- | --- |
| `schema` | `"trew/standards/v1"` |
| `repository` | The repository's name on the compliance page, such as `acme/widgets`. |
| `set` | The standards set the page compares against, such as `acme/standards`. The report writes it as `board.rules_from`. |

## `[layout]`: where plans, ADRs and docs live

| Key | Holds |
| --- | --- |
| `plans` | The folder of plans, such as `docs/plans`. |
| `adrs` | The folder of architecture decision records. |
| `docs` | The folder of docs. |
| `max_words` | The words a Markdown file in these folders holds before it becomes a folder of the same name with an `index.md`. |

Every key is optional. A missing folder is refused with
`trew::standards::layout_missing`, and one outside the repository with
`trew::standards::invalid`. `trew validate`
warns about each Markdown file under the folders that holds more than 80%
of `max_words`, counting words separated by whitespace. Size never fails a
run.

## `[[rule]]`: a rule of the repository's own

| Key | Holds |
| --- | --- |
| `id` | The rule's id, a letter or digit followed by letters, digits, `.`, `_` or `-`. It is unique in the file. Its full name is `local/<id>`. |
| `text` | What the rule requires. |
| `check` | How the rule is checked, as text. trew never runs it. |
| `max_age_days` | The days a review stays in date, from 1 to 3650, 90 unless set. Any other number is refused with `trew::standards::invalid`. |
| `reviewed` | A review, `{ by = "<who>", on = <date> }`. A `[[review]]` may give more. |

## `[[adopt]]`: rules from an adoption map

| Key | Holds |
| --- | --- |
| `file` | The adopted file, from the repository's root. An absolute path, a `..` component, or a link that resolves outside the root is refused with `trew::standards::adopted_outside`; a missing file with `trew::standards::adopted_missing`. |

trew picks the reader by the file's `schema`. It reads
`rust-standards/adoption/v1` and `typescript-standards/adoption/v1`, and
refuses any other with `trew::standards::unknown_format`. Each
`[[binding]]` becomes one rule, `rust-standards/<rule>` or
`typescript-standards/<rule>`, whose text is the binding's `note`, or the
files in `owners` when it has none, and whose check is its `checks`,
joined.

## `[[review]]`: a review of a declared rule

| Key | Holds |
| --- | --- |
| `rule` | A declared rule's full name, such as `rust-standards/BASE-50` or `local/threat-model`. Any other name is refused with `trew::standards::unknown_rule`. |
| `by` | Who reviewed it. |
| `on` | The day of the review. |
| `max_age_days` | The days it stays in date, from 1 to 3650, which replaces the rule's own while this is its newest review. |

A rule keeps every review. The newest is the one with the latest `on`;
of two on the same day, the one with the shorter maximum age; and of two
with the same age, the one whose `by` sorts first. That
review's `max_age_days` applies, or else the rule's own, whatever order the
entries come in. A review dated after the day of the report counts as the
date says, and its row warns that the date is in the future.

## `[[group]]`: rules a results file supplies

| Key | Holds |
| --- | --- |
| `name` | The group's name, which its rules' names start with, such as `scan` for `scan/secrets`. It cannot be `local`, `groups` or the group of an adopted file. |
| `title` | The group's title on the compliance page, its name unless set. |

## Results files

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
also gives its `text`. `result` is `pass`, `fail` or `not_run`. `trew
report` refuses the file, writes no report and exits with 1 when it holds
more than 16 MiB (`trew::results::too_large`), is not such a document
(`trew::results::invalid`), names a rule that is neither declared nor in
a group (`trew::results::unknown_id`), or gives one rule twice, in one
file or across files (`trew::results::duplicate_id`). It warns about a
file past 8 MiB.

## What the report says

| Source | `result` in the report | Page state |
| --- | --- | --- |
| `pass`, or a review in date | `within` | current |
| `fail` | `over` | failing |
| `not_run` | `unreadable`, with its `code` | not readable |
| A review older than `max_age_days` | `stale` | stale |
| No result and no review | `no_run` | stale |

A result wins over a review. The report has one group for each adopted
standard, one for each `[[group]]` and one named `local`, in that order.
Rule ids are `/rules/<group>/<id>`.
