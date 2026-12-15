# Concern groups, indexes and version pins

crumbkit's standards share one list of concern groups, such as
`language-version` (Language version) and `testing` (Tests), in
crumbkit/standards' `groups.toml`. Every rule of a standard names one
group in its profile table. A report can then show one concern, such as
the pinned language version, across repositories that adopt different
standards. trew names no standard and no group itself: it learns both
from the index each repository commits (ADR 7).

## What the report says

- An adopted rule's `groups` names its standard, then its concern group:
  `acme-standards/BASE-58` is in `/rules/groups/acme-standards` and
  `/rules/groups/language-version`.
- The report lists each concern group that holds at least one rule or
  [suite](suites.md), after the adopted standards and before the
  `[[group]]` entries, in the order of the first rule, then the first
  suite, that names it, titled from the index. Its counts and state
  include every member.
- A `[[group]]` whose `name` is a concern group an index titles, such as
  `language-version`, is that concern group. The rules a results file
  supplies for it, and the rules its own pins and limits declare, share the row with
  the adopted rules in it. Its title is the index's title.
- A compliance page draws a concern group as one row with
  `[matrix] one_row = ["/rules/groups/language-version"]`.

## The committed index

A repository commits the index of each standard it adopts and names it in
`[[adopt]] index` (ADR 6). trew never reads a standard at run time.
`scripts/write-index` prints an index from crumbkit/standards and the
standard at named commits. Run it from a checkout of trew, because the
adopting repository does not have the script, and move its output into
place only when it succeeds:

```sh
scripts/write-index standards=<commit> acme-standards=<commit> \
  source=acme/acme-standards >/tmp/index.toml &&
  mv /tmp/index.toml ~/acme/widgets/standards/acme-standards.toml
```

With no folder before the commits, the script clones both repositories
into a temporary folder from https://github.com, or from the base URL in
`WRITE_INDEX_GIT_BASE`. Given a folder, such as `~/src`, it reads clones
already fetched there under their own names. It reads each commit with
`git archive` and changes no clone. It stops with 2 and prints nothing
when it cannot clone or read a commit, the standard has no profiles,
rule-groups fails, a rule is in two profiles, a group has no title, or `profiles/pins.toml` or `profiles/limits.toml` is not TOML,
holds no `[[pin]]` or `[[limit]]` or holds another key, so a redirect
straight into the committed index would empty it. It reads both files with
python3's tomllib, so it needs python3 3.11 or newer.

An index (`trew/index/v3`, described by
`schemas/trew-index-v3.schema.json`) holds:

| Key | Holds |
| --- | --- |
| `schema` | `trew/index/v3`. trew reads v2 with a warning and refuses v1; write it again. |
| `standard`, `source` | The standard's name and repository. |
| `commit`, `groups_commit` | The standard's commit and crumbkit/standards' commit, each 40 lowercase hex digits. |
| `[groups]` | The title of each concern group a rule names, from groups.toml. |
| `[rules]` | Each rule id with `{ group, profile }`: its concern group, from bin/rule-groups, and its profile file's name. |
| `[[pin]]` | Each version pin, copied from the standard's `profiles/pins.toml`. |
| `[[limit]]` | Each word limit, copied from the standard's `profiles/limits.toml`. |

When standards.toml's `set` is `crumbkit/standards` and every index names
the same `groups_commit`, the report writes it as `board.rules_commit`,
the commit of the standards set (ADR 9). With another `set`, or no index,
it writes null.

trew trusts a committed index: it never checks `commit`, so an edited
index can put a rule the standard lacks into a concern group. CI can run
`scripts/write-index` at the named commits and compare.

## Version pins and word limits

A pin says where a repository pins the release of its language or tool,
and a limit says how many words each file of one name may hold. An index
and a `[[group]]` declare both, and `trew report` judges them.
[pins.md](pins.md) and [limits.md](limits.md) give their formats.

## Warnings

No warning fails a run. `trew validate` prints each one with its line and
lists it in `group_warnings` of `--json`, and `trew report` prints it in
its note.

| Code | When | Next step |
| --- | --- | --- |
| `trew::standards::index_absent` | An `[[adopt]]` entry names no `index`. Its rules are reported under their standard only, with no concern group, no pin and no word limit. | Write the index with `scripts/write-index` at a commit of the standard that has concern groups and `profiles/pins.toml`, such as its newest, because the commit the map names may predate both. Moving the map's commit to that commit takes a new version of the standard: take that version's baseline changes and move the lane commit in the same change, as the standard's adoption.md says. Then commit the index and name it in `index`. |
| `trew::standards::index_v2` | An index is `trew/index/v2`, so trew cannot tell which rules the map's profiles adopt, and reports no rule of that standard as `not_reported`. | Run `scripts/write-index` again. |
| `trew::standards::not_indexed` | An adoption map binds a rule that its index lacks, because the rule is newer than the commit the index names. The warning names the index and its commit. | Run `scripts/write-index` at a newer commit. |
| `trew::standards::group_title` | Two indexes, or an index and a `[[group]]`, give one concern group different titles. The first index in `[[adopt]]` order wins. | Write the indexes from one crumbkit/standards commit, or remove the `[[group]]`'s `title`. |
| `trew::standards::mixed_commits` | `set` is `crumbkit/standards` and the indexes name different `groups_commit`s. The report's `board.rules_commit` is null. | Write the older indexes again at the newest of the commits the warning names, keeping each standard's own commit. |
