# trew's report holds suite results in their concern groups and the commit of the standards set

The Board change of the same name holds the full text of this plan. This copy leaves out its UX, Data, Failure paths, Consumers and Lifecycle sections, which docs/standards-toml/suites.md and the changelog now cover.

## Problem

compliance-site's pages show suite results, count them in concern groups and name the commit of the standards set. trew writes these pages' reports, and always writes an empty `suites` list, zero suite counts and a null `board.rules_commit`. A page built from the ten real reports of 6 December shows none of the three.

## Outcome

**Suites.** standards.toml may declare a suite:

```toml
[[suite]]
name = "gates"
groups = ["testing"]
cases = ["lane", "contract"]
```

A results file gives each case as an ordinary entry, `{"id": "gates/lane", "result": "pass"}`. The shape of `trew/results/v1` does not change, and trew still runs no check.

`trew report --out` writes one suite per declaration:

- `id` is `/suites/<repository>-<name>`, such as `/suites/trew-gates`, with the repository's name without its owner. The page pairs suites of several repositories by that form. `cases` is the number of cases, and `groups` is sorted `/rules/groups/<group>` paths.
- A failed case makes the outcome `fail`, and `failed` lists each one with a null `note`, so no script output is published. When every case passed, the outcome is `pass`.
- With no failure, a `not_run` case gives a null `run` and the case's code. A case with no result gives a null `run` and a null code. Both count as `no_run`.
- The run's `finished` is the report's `generated`, its `commit` the report's commit, its `commits_since` 0, and its id `<suite id>/runs/<generated as 20261206T195245Z>`. Outside git, `commit` and `commits_since` are null, with the code `trew::suites::no_commit`.

Each group counts its suites as pass, fail or no_run. A failed suite makes the group's state `failing`, and one with no run makes it `stale` unless something worse does. A group that only a suite names is listed with its index title.

**Standards commit.** Each index holds `groups_commit`, the crumbkit/standards commit it was written from. When `set` is `crumbkit/standards` and every index names the same commit, trew writes it as `board.rules_commit`. When they differ, it writes null and warns `trew::standards::mixed_commits`, naming each index and its commit. With another `set` or no index, it writes null without a warning.

**trew's own report.** trew declares the suite above, its results script prints both cases, and `standards/rust-standards.toml` is written again at the standards commit that `standards/crumbkit.toml` names, with rust-standards' commit unchanged. CI builds trew from the checkout, so trew's column changes at merge, before any release.

The version becomes 0.3.0, and `TREW_VERSION` in compliance.yml becomes v0.3.0, as 0.2.0 did in its own change. Callers pin a commit, so none is affected until it moves its pin.

## Out of scope

- Suites in the printed output of `trew report` and `trew list`.
- A reason for a failed version pin, which has its own task.
- Moving `COMPLIANCE_SITE_REV`, which ci.yml keeps to a pull request of its own. The compliance-site change tests the groups and the commit on the newest builder.

## Tests

Tests come first, and each refusal above has an admitted twin.

### What the tests prove

- Each outcome above writes the suite, the group counts and the state, and the report passes the rules/report/v3 schema.
- The commit is written for one commit, and null for mixed commits, another set and no index.
- The fixture repository gains a passing, a failing and an unrun suite and `set = "crumbkit/standards"`. Its golden report replaces the placeholders with a fixed valid time and commit, so compliance-site can build a page from the same bytes.
- The contract test builds the page with the pinned compliance-site and finds each suite row's state.
- trew's own script, standards.toml and ci.yml name the same cases.

### What the tests do not prove

- That a suite's cases cover what its name suggests.
- That a repository's indexes name the newest standards commit.

## Lasting decisions

ADR 9: a suite is declared cases that a results file judges, and the set's commit comes from the indexes. It says why trew's code names crumbkit/standards: the index format defines `groups_commit` as that repository's commit.
