# standards.toml v3

trew reads `standards.toml` at the repository's root and runs nothing it
names. An unknown key, a wrong value or a broken reference refuses the
file with its line and a code; `trew` exits with 1. So does a path
that holds a control or invisible character other than a zero-width joiner
or non-joiner, with `trew::standards::invalid`.
`schemas/trew-standards-v3.schema.json` is its JSON Schema.

## Top level

| Key | Holds |
| --- | --- |
| `schema` | `"trew/standards/v3"`, `v2` without [jobs](standards-toml/jobs.md), `v1` without [opt-outs](standards-toml/declarations.md). |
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
warns about each Markdown file there that holds more than 80% of
`max_words`. Size never fails a run.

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
| `index` | The index of the file's standard, from the repository's root, resolved like `file`. A missing index is refused with `trew::standards::index_missing`. Without it, trew warns with `trew::standards::index_absent` and reports the map's rules under their standard only. |

The file's `schema` is `<standard>/adoption/v1`, and trew names no
standard of its own. The `[[binding]]`s of each rule id become one rule,
such as `acme-standards/<rule>`, whose text is each `note`, or else
`owners`, and whose check is all `checks`, in map order.
Each adopted rule also joins the concern group its index names, and takes
the index's [pins](standards-toml/pins.md),
[limit](standards-toml/limits.md),
[Dependabot check](standards-toml/dependabot.md) and
[secrets check](standards-toml/secrets.md). trew reads only the
`[[exception]]`s of a limit or Dependabot check. The report names the
map's [version](standards-toml/standard-versions.md).
[concern-groups.md](standards-toml/concern-groups.md) describes the index.

| Code | When |
| --- | --- |
| `trew::standards::unknown_format` | The file's `schema` is not `<standard>/adoption/v1`. |
| `trew::standards::index_missing` | The index does not exist. |
| `trew::standards::unreadable` | The index cannot be read. |
| `trew::standards::index_invalid` | The index is not TOML, is v1, has an unknown or missing key, a bad commit, an id that is not a word, a group with no title, or a malformed pin, limit or check. |
| `trew::standards::index_mismatch` | The index's `standard` differs from the map's, or two maps of one standard name different indexes. |
| `trew::standards::adopted_invalid` | The map breaks its schema, has a malformed exception, or its standard is named `local`, `groups` or a concern group an index names. |

## `[[review]]`: a review of a declared rule

| Key | Holds |
| --- | --- |
| `rule` | A declared rule's full name, such as `acme-standards/BASE-50` or `local/threat-model`. Any other name is refused with `trew::standards::unknown_rule`. |
| `by` | Who reviewed it. |
| `on` | The day of the review. |
| `max_age_days` | The days it stays in date, from 1 to 3650, which replaces the rule's own while this is its newest review. |

A rule keeps every review. The newest has the latest `on`; of two on the
same day, the shorter maximum age; and of two with the same age, the `by`
that sorts first. That review's `max_age_days` applies, or else the rule's
own. trew judges dates in UTC. A review dated after today counts as the
date says, and its row warns.

## `[[group]]`: rules a results file supplies or trew judges

| Key | Holds |
| --- | --- |
| `name` | The group's name, which its rules' names start with, such as `scan` for `scan/secrets`. It cannot be `local`, `groups` or the group of an adopted file. |
| `title` | The group's title on the compliance page, its name unless set. A group named with a concern group an adopted index titles, such as `language-version`, takes the index's title, and `trew validate` warns with `trew::standards::group_title` when `title` differs. |
| `[[group.pin]]` | A version [pin](standards-toml/pins.md) of a rule of the group. A malformed or repeated pin is refused with `trew::standards::invalid`. |
| `[[group.limit]]` | A word [limit](standards-toml/limits.md) of a rule of the group. A malformed one is refused with the same code. |

## `[[suite]]`: cases reported as one result

[suites.md](standards-toml/suites.md) describes its keys, refusals and
result.

## Results files and the report

[results.md](standards-toml/results.md) describes the results file, the
refusals of `trew report`, and what the report says for each rule.
