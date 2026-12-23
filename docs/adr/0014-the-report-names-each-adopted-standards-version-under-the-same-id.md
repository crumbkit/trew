# 14. The report names each adopted standard's version, under the same id

Status: accepted.

Date: 2026-12-23.

## Decision

The report `trew report --out` writes has the list `standards`: each
adopted standard with its source repository, version and commit. The
version and the commit are those that the adoption map's `standards` key
names. A map without the key gives the commit of its standard's index and
no version. The source is the index's.

A part that trew cannot read is null, and it never refuses the map or
takes a value from somewhere else. When a map names a version and no
readable commit, the commit is null, and not the index's.

Two maps of one standard give one entry when they name the same version
and commit, and otherwise one each.

The report keeps the id `trew/compliance-report/v1`. Its schema describes
`standards` and does not require it, because the reports of trew 0.8.0 and
older have the same id and lack the list.

## Why

The compliance page can show which version of a standard each repository
follows only when the report says so. The adoption map already holds it.

KIT-4 of crumbkit's standard lets a document gain an optional field under
one version, but not when its schema refuses unknown fields, unless a dated
entry gives the reason. This schema's root refuses them. The reason to
add the field without a new id, on 2026-12-23, is:

- The one known reader is compliance-site. Its
  `src/compliance/report.rs::Report` ignores fields it does not know, so
  every released version that reads trew's report still builds its page from
  a new one. trew's `contract` job builds one with the commit that CI pins.
- A reader that knows only `trew/compliance-report/v1` calls a report with
  a new id invalid. Each page would lose a repository from the day that
  repository took the new trew until the page took a new compliance-site.

This ADR holds the entry, because the crumbkit release that trew uses has
no ignore file for it.

## What it rules out

- A program that validates reports with the schema of trew 0.8.0 or older
  refuses a new report. It takes the new schema first.
- Reading the absence of `standards` as "adopts no standard". A repository
  that adopts none has an empty list.
- Checking that the version and the commit belong together, that the commit
  exists, or that either is the newest. trew reads no network.
- Removing, renaming or requiring a field under this id. Such a change
  takes a new id.
