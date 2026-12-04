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
| `index` | The index of a standard trew does not ship, from the repository's root, resolved like `file`. A missing index is refused with `trew::standards::index_missing`. |

trew picks the reader by the file's `schema`, `<standard>/adoption/v1`.
It ships the indexes of rust-standards, typescript-standards and
swift-standards, whose maps take no `index`. Any other standard is read
from the index the repository commits, in the format
[standards-toml/concern-groups.md](standards-toml/concern-groups.md)
describes. Each `[[binding]]` becomes one rule, such as
`rust-standards/<rule>`, whose text is the binding's `note`, or the files
in `owners` when it has none, and whose check is its `checks`, joined.
Each adopted rule also joins the concern group its standard's index
names.

| Code | When |
| --- | --- |
| `trew::standards::unknown_format` | The standard is neither built in nor given an `index`. |
| `trew::standards::index_built_in` | A built-in standard's map names an `index`, or an index's `standard` is built in. |
| `trew::standards::index_missing` | The index does not exist. |
| `trew::standards::unreadable` | The index cannot be read. |
| `trew::standards::index_invalid` | The index is not TOML, has an unknown or missing key, a bad commit or an id that is not a word. |
| `trew::standards::index_mismatch` | The index's `standard` differs from the map's, or two maps of one standard name different indexes. |
| `trew::standards::adopted_invalid` | The map breaks its schema, or its standard is named `local`, `groups` or a shared concern group's id. |

trew trusts a committed index: it never checks `commit`, so an edited
index can put a rule the standard lacks into a concern group. CI can run
`scripts/write-index` at the named commits and compare.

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
entries come in. trew judges every date against the current day in UTC,
so a review dated today east of UTC can be a day after the day of the
report. A review dated after the day of the report counts as the date
says, and its row warns that the date is in the future.

## `[[group]]`: rules a results file supplies

| Key | Holds |
| --- | --- |
| `name` | The group's name, which its rules' names start with, such as `scan` for `scan/secrets`. It cannot be `local`, `groups` or the group of an adopted file. |
| `title` | The group's title on the compliance page, its name unless set. A group named with a shared concern group's id, such as `language-version`, takes that group's title, and `trew validate` warns with `trew::standards::group_title` when `title` differs. |

## Results files and the report

[standards-toml/results.md](standards-toml/results.md) describes the
results file a team's script writes, the refusals of `trew report`, and
what the report says for each rule.
