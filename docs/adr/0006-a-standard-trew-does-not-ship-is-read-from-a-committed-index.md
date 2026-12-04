# 6. A standard trew does not ship is read from a committed index

Status: accepted. Its built-in clause is superseded by
[ADR 7](0007-trew-names-no-standard-and-judges-declared-version-pins.md).

## Decision

A repository that adopts a standard trew does not embed commits that
standard's rule-to-group index and names it in its `[[adopt]]` entry's
`index`. The index has the format of the indexes trew embeds:
`standard`, `source`, `commit`, `groups_commit` and a `[rules]` table
that maps each rule id to its concern group, as crumbkit/standards'
`bin/rule-groups` prints them. `scripts/write-index` writes one, and
`scripts/refresh-standards` writes the embedded ones with it.

trew takes the map's standard from its `schema`,
`<standard>/adoption/v1`, and reads every standard's `[[binding]]`
entries with one reader. rust-standards, typescript-standards and
swift-standards keep their embedded indexes, and their maps take no
`index`.

## Why

Before this, each new standard needed a trew release with its index
embedded. A committed index lets a repository adopt any standard with no
trew release, and the index names the commits it was written from, so a
reader of the repository sees which version of the standard its report
reflects. Moving the built-ins onto committed indexes would change every
adopting repository for no present need, so it waits for one.

## What it rules out

- An `index` on a map of a built-in standard, and an index whose
  `standard` is built in: trew refuses both with
  `trew::standards::index_built_in`. Two maps of one standard that name
  different indexes are refused with `trew::standards::index_mismatch`.
  So one standard never has two indexes.
- An index read from outside the repository or fetched at run time.
- A standard named `local`, `groups` or a shared concern group's id,
  because the report names every group `/rules/groups/<name>`.
- A concern group that trew's copy of `groups.toml` lacks: the rule is
  reported under its standard only, with the warning
  `trew::standards::unknown_concern`, until a trew release with a newer
  list.

## Consequences

trew trusts a committed index. It never checks that `commit` exists or
that the standard at that commit defines each rule, so a hand-edited
index can put a rule the standard lacks into a shared concern group, and
the report shows it there with no warning. Checking the commits is out
of scope. A repository that wants the check runs `scripts/write-index`
at the named commits in CI and compares the output with its index.
