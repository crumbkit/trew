# 9. A suite is declared cases, and the set's commit comes from the indexes

Status: accepted.

## Decision

A suite is a `[[suite]]` of standards.toml: a name, the concern groups
that count it, and its cases. A results file judges each case as an
ordinary entry, `<suite>/<case>`, so `trew/results/v1` keeps its shape and
trew still runs no check. `trew report --out` writes one suite result for
each declaration, as a run of the report's own time and commit. A failed
case is named without what its script printed.

trew's own suite is `gates`, whose cases are the lanes of ADR 4. A lane
added to ci.yml also gets a case there.

The report's `board.rules_commit` is the commit of the standards set. trew
takes it from `groups_commit` of the indexes the repository commits, when
standards.toml's `set` is `crumbkit/standards` and every index names the
same commit. When they differ, trew names no commit and warns
`trew::standards::mixed_commits`.

## Why

A compliance page shows a suite as one row and pairs the suites of several
repositories by name. Declaring the cases tells trew when one is missing,
so a script that stops reporting a case leaves the suite with no run
instead of a pass. The results file already carries a result, a code and
the refusals for a bad id, so a second file format would repeat them.

A case's output can hold anything a script printed, and the report of a
public repository is public. The name of the failed case is enough to
find its log.

trew's code names `crumbkit/standards`, although ADR 7 says that trew names
no standard. The index format defines `groups_commit` as a commit of that
repository, which holds the concern groups and is no standard itself. A
set of any other name has commits that no index records, so writing
`groups_commit` for it would be false. The name is one constant beside the
index's type.

## What it rules out

- A suite that trew runs, or whose cases a results file makes up.
- A note on a failed case.
- A commit of the set given by hand, in standards.toml or as a flag, which
  could differ from the commit the groups came from.
- Choosing one of several commits. The repository writes its older indexes
  again instead.
