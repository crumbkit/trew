# Word limits

A limit says how many words each file of one name may hold. A standard
declares its limits in `profiles/limits.toml`, which write-index copies
into the index, and a repository adopts one by binding its rule in the
adoption map. A repository's `[[group]]` may declare limits of its own as
`[[group.limit]]`:

```toml
[[group]]
name = "size"

[[group.limit]]
rule = "runbook-words"
files = "RUNBOOK.md"
max_words = 800
```

This declares `size/runbook-words`, whose text is "Each file named
RUNBOOK.md holds at most 800 words."

| Key | Holds |
| --- | --- |
| `rule` | The rule's id: an id of the index's `[rules]`, or the id of a rule of the group. A rule has one limit, and no pin beside it. |
| `files` | One file name, such as `AGENTS.md`, with no folder and none of `*`, `?`, `[`, `]` and `\`. |
| `max_words` | The most words each file may hold, a whole number above 0. |

A malformed limit is refused with `trew::standards::index_invalid` in an
index and `trew::standards::invalid` in a `[[group]]`.

## What is counted

A limit covers every file of its name that git tracks or would add, so a
new file counts before `git add` and an ignored one never does. An index's
limit covers the files in the adoption map's folder and every folder under
it. A group's limit covers the whole repository. A tracked file that is
deleted from the checkout is left out.

Words are separated by whitespace and counted over the whole file. This is
how `[layout] max_words` counts them too.

`trew report` judges each rule that has a limit. A results file that also
gives that rule is refused with `trew::results::duplicate_id`.

| State | When |
| --- | --- |
| `current` | Every file is within its limit. |
| `failing` | A file is over its limit. |
| `not_readable`, `trew::limits::no_file` | No file has the name, so renaming a file does not turn the check off. A repository without the file leaves the rule unbound. |
| `not_readable`, `trew::limits::unlisted` | git cannot list the files, as outside a git checkout. |
| `not_readable`, `trew::limits::unreadable` | A file is not UTF-8, is not a regular file or resolves outside the repository, and no other file is over. |

The row names the file furthest over its limit, or else the one nearest to
it, and then each further file that is over. `trew report --out` writes the
names, word counts and limits of the files to the report, at most 20 files
in each list.

## The `limit` field of `--json`

`trew report --json` gives each row whose rule has a word limit the field
`limit`. A row without a word limit does not have it.

```json
{"max_words": 200, "files": [
  {"file": "AGENTS.md", "words": 352, "max_words": 400, "reason": "It covers two tools until they are split."},
  {"file": "ui/AGENTS.md", "words": 0, "max_words": 200}
], "uncounted": [
  {"file": "docs/AGENTS.md", "why": "docs/AGENTS.md is not UTF-8"}
], "code": "trew::limits::unreadable"}
```

| Key | Holds |
| --- | --- |
| `max_words` | The limit as declared. |
| `files` | Every file that was counted, in the order of the row, with its words and its own limit. `reason` is there only when an exception changes the limit of that file. |
| `uncounted` | Each file that could not be counted, and why. It is absent when there is none, so a file in `files` with 0 words is empty. |
| `code` | The code of a `not_readable` row, from the table above. It is absent in any other state. `files` is empty when the code is `no_file` or `unlisted`. |

## Changing a shared limit

A shared limit and a repository's own limit for the same files are two
rules, and both must hold. Only an `[[exception]]` in the adoption map
changes a shared limit, and only for the files it names:

```toml
[[exception]]
rule = "SIZE-1"
paths = ["AGENTS.md"]
max_words = 400
reason = "It covers two tools until they are split."
```

`max_words` replaces the shared limit for those files, and may be higher or
lower. Each path is from the map's folder and ends in the limit's file
name. `trew report` prints the reason under the row, and the written report
leaves it out.

trew refuses an exception with `max_words` as
`trew::standards::adopted_invalid` when it has no reason or no path, sets 0
words, names a file twice or a file the limit cannot cover, or names a rule
that the map does not bind or that has no limit. trew does not read an
exception without `max_words`.

## Failing a pull request

`trew report --gate` exits with 1 when a rule is `failing` or
`not_readable`. A `stale` rule passes, because a pull request has no
results for the rules that only main judges. A suite's result does not
change the exit code.

The reusable workflow compliance.yml runs it when a caller sets
`gate: true`, and then uploads no report. Its header shows the job. `gate`
needs the workflow at the commit of the tag v0.4.0 or a newer one.

trew v0.3.0 and older refuse an index or a `[[group]]` that holds a limit. A
repository that calls trew's compliance.yml moves the workflow's commit to
that of the tag v0.4.0 or a newer one in the pull request that adds its first
limit.
