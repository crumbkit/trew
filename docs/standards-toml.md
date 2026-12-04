# standards.toml v1

trew reads `standards.toml` at the repository's root. An unknown key, a
wrong value or a `[layout]` table refuses the whole file with its line, and
`trew` exits with 2 before it runs anything.

## Top level

| Key | Holds |
| --- | --- |
| `schema` | `"trew/standards/v1"` |
| `repository` | The repository's name on the compliance page, such as `acme/widgets`. |
| `set` | The standards set the page compares against, such as `acme/standards`. The report writes it as `board.rules_from`. |

## `[[rule]]`: a rule of the repository's own

| Key | Holds |
| --- | --- |
| `id` | The rule's id, a letter or digit followed by letters, digits, `.`, `_` or `-`. It is unique in the file. |
| `text` | What the rule requires. |
| `check` | A shell command, the word `"review"`, or a table `{ kind = "<name>", ... }` for a check kind a custom binary adds. |
| `timeout_s` | For a command, the seconds it may run, 600 unless set. |
| `reviewed` | For a review, `{ by = "<who>", on = <date> }`. |
| `max_age_days` | For a review, the days it stays in date, 90 unless set. |

A rule's full name is `local/<id>`, as in `trew check --rule local/readme`.

A command runs with `sh -c` from the repository's root, inherits trew's
environment and reads nothing on standard input. It passes when it exits
with 0. Any other exit fails the rule, except 126 and 127, which mean the
shell could not start the program, so the rule reads as not run. A command
that outlives its timeout or prints more than 1 MiB on one stream is
stopped with its whole process group and reads as not run.

A review is current while `reviewed.on` is at most `max_age_days` days
old, stale after that, and never reviewed without `reviewed`. Stale and
never reviewed rules warn but do not change the exit code.

## `[[adopt]]`: rules from an adoption map

| Key | Holds |
| --- | --- |
| `file` | The adopted file, from the repository's root. An absolute path, a `..` component, or a link that resolves outside the root is refused with `trew::standards::adopted_outside`, because the file names commands that trew runs. |

trew picks the reader by the file's `schema`. It reads
`rust-standards/adoption/v1` and `typescript-standards/adoption/v1`. Each
`[[binding]]` becomes one rule, `rust-standards/<rule>` or
`typescript-standards/<rule>`, whose text is the binding's `note`, or
the files in `owners` when it has none. Each `checks` entry that starts
with `$ ` is a shell command, which runs as a `[[rule]]` command does,
from the repository's root and not from the adopted file's directory; a map
at `ui/typescript-standards.toml` writes `$ cd ui && pnpm lint`. The other
entries are prose, which together
form one review check of the rule, as does a binding with no checks. A rule's
result is the worst of its checks. A profile rule with no binding is not
reported.

## `[[review]]`: a review of an adopted rule

| Key | Holds |
| --- | --- |
| `rule` | The adopted rule's full name, such as `rust-standards/BASE-50`. |
| `by` | Who reviewed it. |
| `on` | The day of the review. |
| `max_age_days` | The days it stays in date, 90 unless set. |

## `[[import]]`: rules another tool judges

| Key | Holds |
| --- | --- |
| `name` | The import's name, which is also its group, such as `scan`. It cannot be `local`, which the repository's own rules use, or `groups`, because the report names each group `/rules/groups/<name>`. |
| `kind` | The rule source, `"command"` unless set. |
| `command` | A shell command that prints a `trew/results/v1` document. |
| `timeout_s` | The seconds it may run, 600 unless set. |

The command prints one JSON document on standard output:

```json
{"schema": "trew/results/v1", "rules": [
  {"id": "secrets", "text": "No secret is committed.", "result": "pass"},
  {"id": "licences", "text": "Every licence is allowed.", "result": "fail", "output": "GPL-3.0 in foo"}
]}
```

`result` is `pass`, `fail`, `not_run`, `current`, `stale` or `never`. A
`fail` may give `output`, and a `not_run` may give `code` and `message`.
Each rule's full name is `<name>/<id>`.

trew refuses the import when the command cannot start, exits with a code
other than 0, outlives its timeout, prints more than 1 MiB, prints
something other than such a document, or names one id twice. A refused
import's rules are absent from the report, the report's `refused` list
names it, and `trew check` exits with 1.

## What the report says

| Outcome | `result` in the report | Page state |
| --- | --- | --- |
| Passed, or a review in date | `within` | current |
| Failed | `over` | failing |
| Not run | `unreadable`, with its `code` | not readable |
| Review stale, or never reviewed | `stale` or `no_run` | stale |

The report has one group for each adopted standard, one for each import
and one named `local`, in that order. Rule ids are
`/rules/<group>/<id>`.
