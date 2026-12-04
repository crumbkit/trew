# 7. trew names no standard and judges declared version pins

Status: accepted. It supersedes the built-in clause of
[ADR 6](0006-a-standard-trew-does-not-ship-is-read-from-a-committed-index.md)
and the language-version script of
[ADR 5](0005-trews-own-report-carries-its-language-version-rule.md).

## Decision

trew's crates name no language, no standard and no pin file. Every
standard reaches trew through the index the adopting repository commits
and names in `[[adopt]] index`, as ADR 6 set out for a standard trew did
not ship. trew no longer embeds the rust-, typescript- and
swift-standards indexes or crumbkit/standards' groups.toml, and
`scripts/refresh-standards` is deleted.

The index becomes `trew/index/v2`. Beside each rule's concern group it
holds the title of each of those groups, copied from groups.toml, and the
standard's version pins, copied from its `profiles/pins.toml`.
`scripts/write-index` writes it. A v1 index is refused.

A pin is declared data: a rule, a file, the place in the file where the
release sits and the release's shape. A repository's own `[[group]]` may
declare pins too. `trew report` judges each pinned rule against the
repository's files, reading an index's pins in the adoption map's folder,
and a results file that also gives a pinned rule is refused.
`scripts/language-version.sh` and the reusable workflow's
`language-version` input are deleted, and trew's own CI judges its pin
with the trew it builds.

A map with no `index` is read under its standard only, with no concern
group and no pin, and trew warns `trew::standards::index_absent`.

## Why

Each language trew knew needed a trew change and release, both for its
index and for the branch of the script that read its pin file. With the
pins and titles in the index, a standard reaches every report through
the standard's own repository, and trew stays a reader of declared data.
A repository that has not moved keeps calling the workflow at an older
commit, which still downloads v0.1.0 and its script.

## What it rules out

- An index read from outside the repository or fetched at run time, as
  ADR 6 already ruled out.
- A pin that checks whether a release is the newest. That is checked
  outside trew.
- A pin form beyond a TOML key, the first line and a line prefix, until a
  standard needs one.

## Consequences

trew v0.2.0 reads a TOML key pin by parsing the file as TOML, where
v0.1.0's script matched lines. Some files read differently: a `channel`
outside `[toolchain]`, a file that is not valid TOML elsewhere and a
byte order mark and a file that is not UTF-8 passed the script and fail
a key pin; an inline table, a dotted key, an escaped string and a
triple-quoted string failed the script and pass. The first-line and
prefix pins match the script for UTF-8 files whose whitespace is space,
tab, vertical tab or form feed.
