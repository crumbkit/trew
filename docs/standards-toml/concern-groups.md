# Concern groups

crumbkit's language standards share one list of concern groups, such as
`language-version` (Language version) and `testing` (Tests), in
crumbkit/standards' `groups.toml`. Every rule of rust-standards,
typescript-standards and swift-standards names one group in its profile
table. A report can then show one concern, such as the pinned language
version, across repositories that adopt different standards.

## What the report says

- An adopted rule's `groups` names its standard, then its concern group:
  `rust-standards/BASE-58` is in `/rules/groups/rust-standards` and
  `/rules/groups/language-version`.
- The report lists each concern group that holds at least one rule, after
  the adopted standards and before the `[[group]]` entries, titled from the
  shared list. Its counts and state include every member.
- A `[[group]]` whose `name` is a shared id, such as `language-version`, is
  that concern group. The rules a results file supplies for it, such as
  `language-version/go-version`, share the row with the adopted rules in
  it. Its title is the shared title.
- A compliance page draws a concern group as one row with
  `[matrix] one_row = ["/rules/groups/language-version"]`.

## Where trew learns a rule's group

trew does not read the standards at run time. It embeds, under
`crates/trew/standards/`, a copy of `groups.toml` and one index per
built-in standard, which maps each rule id to its group. Each file names
the commit it was written from. `scripts/refresh-standards` writes them
with crumbkit/standards' `bin/rule-groups`:

```sh
scripts/refresh-standards ~/src standards=<commit> \
  rust-standards=<commit> typescript-standards=<commit> \
  swift-standards=<commit>
```

`~/src` holds a clone of each repository under its own name, already
fetched. The script reads each commit with `git archive` and changes no
clone.

## A committed index

A repository that adopts any other standard commits that standard's
index and names it in `[[adopt]] index` (ADR 6). `scripts/write-index`
prints it, in the format of the embedded indexes, from clones of the
standard and of crumbkit/standards. Run it from a checkout of trew,
because the adopting repository does not have the script, and move its
output into place only when it succeeds:

```sh
scripts/write-index ~/src standards=<commit> ruby-standards=<commit> \
  source=acme/ruby-standards >/tmp/index.toml &&
  mv /tmp/index.toml ~/acme/widgets/standards/ruby-standards.toml
```

The index holds `standard`, `source` (crumbkit/<standard> unless given),
`commit` and `groups_commit`, each commit 40 lowercase hex digits, and a
`[rules]` table of rule ids and concern group ids.
`schemas/trew-index-v1.schema.json` is its JSON Schema. The script stops
with 2 and prints nothing when it cannot read a commit or rule-groups
fails, so a redirect straight into the committed index would empty it.

## Warnings

Neither warning fails a run. `trew validate` prints each one with its line
and lists it in `group_warnings` of `--json`, and `trew report` prints it
in its note.

| Code | When | Next step |
| --- | --- | --- |
| `trew::standards::not_indexed` | An adoption map binds a rule that its standard's index lacks, because the rule is newer than the commit the index names. The warning names a committed index's path and commit. The rule is reported under its standard only. | For a built-in standard, use a trew release whose index is newer. For a committed index, run `scripts/write-index` at a newer commit. |
| `trew::standards::unknown_concern` | A committed index puts a rule in a concern group that trew's copy of `groups.toml` lacks. The rule is reported under its standard only. | Fix the index if it was edited by hand, or write it again with `scripts/write-index`. If the group is new, use a trew release with a newer `groups.toml`. |
| `trew::standards::group_title` | A `[[group]]` named with a shared id sets another `title`. trew uses the shared title. | Remove `title`, or give the group a name of its own. |
