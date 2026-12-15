# 11. Every rule of an adopted profile has a result, in trew's own report

Status: accepted.

## Decision

A repository's report gives every rule of every adopted profile a result.
A rule that a map binds is judged as before. For any other rule of a
`trew/index/v3` index, standards.toml's `[[opt_out]]` gives `opted_out`
and its `[[not_applicable]]` gives `not_applicable`, each with a reason and
an optional link. A rule of a profile that the map does not adopt is
`not_applicable`, with trew's own reason. A rule of an adopted profile that
nothing accounts for is `not_reported`. The report lists it in its groups
and counts it by its result, but it does not change a group's state, so a
group whose measured rules all pass stays `passing`.

The index gives each rule its profile, and the map's `profiles` say which
profiles it adopts. A map without `profiles` adopts every rule.

The report is `trew/compliance-report/v1`: Board's `rules/report/v3` with
the three results and each rule's `reason`, `link` and `declared_by`. The
rows that `trew report --json` prints gain the same three states and a row
for each rule that no binding measures, so they take the id
`trew/report/v2`.

## Why

The compliance page drew one dash for a rule that does not apply, one the
repository decided against, and one nobody decided. Only the repository
knows which, so standards.toml records it, beside the rest of what the
repository declares.

trew knows no standard (ADR 7), so the profiles come from the index and
the map, both committed in the repository.

Board owns `rules/report/v3`. A changed shape takes a new id, and the id is
trew's own so that Board's schema does not change under it. Two shapes never
share one id, so the written report does not take a `trew/report` id,
which names the rows `trew report --json` prints, and those rows move from
`trew/report/v1` to `trew/report/v2` because their states changed.

A repository can have dozens of rules that nothing accounts for when it
first writes a v3 index. The owner chose to list them and not count them,
so they do not turn every group stale.

## What it rules out

- Reading a path-scoped `[[exception]]` of a map as an opt-out.
- Declaring a rule that a map binds, or one rule twice.
- A `not_reported` result for a standard whose index is version 2.
