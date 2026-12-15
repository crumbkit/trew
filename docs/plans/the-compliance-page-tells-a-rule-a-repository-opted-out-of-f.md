# The compliance page tells a rule a repository opted out of from one that does not apply, and flags an imposed rule a repository never accounted for

The owner's change of the same name holds the full plan, which also
covers compliance-site and each repository. This copy keeps trew's part.

## Problem

The compliance page draws a dash for any rule a report does not list. One
dash covers a rule that does not apply, one the repository decided not to
meet, and one nobody decided. trew 0.4.0 lists only bound rules, so 146
rules of adopted profiles are in no report.

## Outcome

- A repository declares an opt-out or a not-applicable rule in
  standards.toml, with a required reason and an optional decision or issue
  link. trew's report carries every rule of each adopted profile, each
  with a result.

## Design

- `trew/index/v3`: each rule gives `{ group, profile }`. trew still reads a
  v2 index, warns `trew::standards::index_v2`, and writes no not_reported
  entry for that standard. scripts/write-index writes v3.
- `trew/standards/v2` adds `[[opt_out]]` and `[[not_applicable]]`: `rule`
  (full name), `reason` (1 to 1,000 characters), optional `link` (an https
  address). v1 still reads. trew refuses a rule outside the adopted
  profiles (`unknown_rule`), a blank or long reason or a non-https link
  (`invalid`), and a rule that is bound and declared, or declared twice
  (`declared_twice`).
- The report is `trew/compliance-report/v1`: the `rules/report/v3` shape plus results
  `opted_out`, `not_applicable` and `not_reported`, and per rule `reason`,
  `link` and `declared_by` (`standards.toml` or `profile`). A rule of a
  profile the map does not adopt reads `not_applicable` with trew's reason
  "The map adopts no <profile> profile." A map with no `profiles` key
  adopts its whole index.

## Order

1. This pull request. Its golden report is the fixture that
   compliance-site pins.
2. compliance-site's pull request merges. Then this pull request moves
   `COMPLIANCE_SITE_REV` to that merge and merges.
3. compliance-site 0.3.0 and trew 0.5.0 are released.

## Lasting decisions

ADR 11.

## Tests

- Each v2 refusal; the v3 index and the v2 warning; profile n/a; the
  golden report with each result; schema snapshots; a v1 standards.toml
  still reports.
