# trew reads every standard and its version pins from declared indexes and names no language

The Board change of the same name holds the full text of this plan. This copy leaves out its UX, Data, Failure paths, Consumers and Lifecycle sections and its list of what could annoy people, which trew's docs and ADR 7 now cover.

## Problem

trew still knows three standards and four languages. adoption.rs and concern.rs embed the rust-, typescript- and swift-standards indexes and crumbkit/standards' groups.toml, and scripts/language-version.sh knows each language's pin file. The owner's decision moves all of that out, so every standard reaches trew the way PR 13 lets a new one reach it.

## Outcome

- **Every index is committed in the adopting repository.** Each `[[adopt]]` names an `index`, written by `scripts/write-index` at a standard commit that has concern groups and `profiles/pins.toml`, and the map's commit moves to that commit, because the commits today's maps pin predate both. Publishing indexes from the standards' own repositories would need trew to fetch at run time, which ADR 6 rules out, and gains nothing while the maps already pin a commit. An `index` path that does not exist is still refused (`index_missing`).
- **The index format becomes `trew/index/v2`** with a `schema` key, a `[groups]` table giving the title of each concern group its rules name (copied from groups.toml at `groups_commit`), and a `[[pin]]` list. trew drops its groups.toml copy and takes titles from the indexes and the repository's `[[group]]` entries; two different titles for one group warn `trew::standards::group_title` and the first in adoption order wins. A v1 index is refused with a message naming write-index; no repository has committed one yet.
- **A pin is declared data.** Each of the three standards commits a `pins.toml` beside its profiles, which write-index copies into the index. A pin names its rule, a file, where the release sits (a TOML key such as `toolchain.channel`, the first line, or the text after a line prefix such as `// swift-tools-version:`), and the release's shape (`x.y.z`, `x.y` or `x.y[.z]`, with an optional literal prefix such as `v`). A rule with several pins passes when all hold. A repository's own `[[group]]` may declare pins for its rules the same way, which is how board pins Rust with no standard.
- **trew judges pins itself.** `trew report` judges each bound rule that has a pin, reading files relative to the adopted map's folder, so `ui/typescript-standards.toml` reads `ui/.node-version`. A missing file or inexact release is `fail` with an output naming the file. A results file that also reports a pinned rule is refused as a duplicate result. language-version.sh, refresh-standards, the embedded indexes, groups.toml and the reusable workflow's `language-version` input are deleted.
- **A map with no `index`** is read, and its rules are reported under their standard only, with no concern group and no pin, and the warning `trew::standards::index_absent` naming the write-index command. The job stays green, and the repository's column on the concern page shows no Language version entry until the index lands.
- trew's crates name no language and no standard; tests use a made-up `example-standards`. ADR 7 supersedes ADR 6's built-in clause. The version becomes 0.2.0.

## Migration order

Report rule ids (`rust-standards/BASE-58` and the others) and the group `language-version` do not change, so the page sees the same rows. A repository that has not moved keeps calling the workflow at d245ad04, which downloads v0.1.0 and its script; both stay published, so its column keeps reporting.

1. rust-, typescript- and swift-standards each commit `pins.toml` (one entry each). trew v0.1.0 ignores the file.
2. This change lands in trew, including trew's own index and ci.yml compliance job, which runs the built binary, so trew's column moves in the same merge. Tag v0.2.0.
3. compliance-site moves first, because this work owns it and it has two maps and a subfolder.
4. deadband, crumbkit-ui and board-app move, one per standard.
5. board moves last: its `[[group]]` gains `title` and a Rust pin.

Each repository's pull request commits its indexes, adds `index` to each `[[adopt]]`, moves each map's commit to the commit its index is written at, which takes a new version of the standard with its baseline changes and lane commit, as the standard's adoption.md says, moves the workflow pin and drops `language-version`. Before merging, the builder runs v0.2.0's `trew report` on the branch and compares its language-version entries with the newest `compliance` artifact on main; after merging, they check that the column reads current.

## Out of scope

Fetching indexes at run time, checking that a pin is the newest release, which is checked outside trew, a Go pin (no repository on the page uses Go), and the by-standard config, which needs no change.

## Tests

Written first and seen failing; each refusal has an admitted twin. End to end with `example-standards`: a pinned binding reports pass, then fail when the file is inexact; a map in a subfolder reads its own folder; a `[[group]]` pin; `index_absent` warns and reports the rules under their standard. One test per pin form and release shape. A v1 index is refused. A test fails if the crates name any of the former standards or pin files. write-index output parses as v2.

## What the tests prove

They prove trew reads a made-up standard's index, titles and pins end to end, judges each pin form, refuses each bad index with its code, and that its crates name no former standard.

## What the tests do not prove

They do not prove that the three real standards' pins.toml files match their profile text, nor that each repository's column reads current after it moves; the comparison before each merge and the page check after it cover that.
