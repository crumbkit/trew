# trew judges a declared word limit, which a shared standard sets and a repository can raise with a reason

The Board change of the same name holds the full text of this plan. This copy leaves out its UX, Data, Failure paths, Consumers and Lifecycle sections, which docs/standards-toml/limits.md and the changelog now cover.

## Problem

crumbkit and starmap each carry their own code to hold AGENTS.md to 200 words. Other repositories have no check, and crumbkit/board (532 words) and crumbkit-ui (352) are over. trew already judges version pins that a standard declares (ADR 7). It cannot judge a word limit, and `trew report` exits with 0 whatever fails.

## Outcome

**Declaring.** A limit has `rule`, `files` and `max_words`, and travels as a pin does. A standard writes `[[limit]]` in `profiles/limits.toml`, `scripts/write-index` copies it into the index, and a repository adopts it by binding the rule. A repository's own limit is a `[[group.limit]]`.

**Files.** `files` is one file name. It covers every file of that name that git tracks or would add, in any folder under the adoption map's, or under the root for a group.

**Counting.** Words are separated by whitespace and counted over the whole file, as `[layout] max_words` and the three existing checks count them.

**Combining.** A shared limit and a repository's own are two rules, and both must hold. Only an exception changes a shared limit.

**Exceptions.** Adoption maps already record departures in `[[exception]]`, which trew does not read. trew will read only those with `max_words`, taking `rule`, `paths` and `reason`. The number replaces the shared limit for those paths.

**Results.** A rule fails when any file is over its limit. A limit that matches no file is `not_readable`, so renaming a file cannot turn the check off. A repository without the file leaves the rule unbound.

**Gate.** `trew report --gate` exits with 1 when a rule is `failing` or `not_readable`. A `stale` rule passes, because a pull request has no results for rules that only main judges. compliance.yml gains the input `gate`, which runs validate and `report --gate` and uploads nothing.

**Report.** The `rules/report/v3` schema does not change. trew fills its budget fields: `checker` with the shared limit, and `used`, `max`, `files` and `over`. `used` and `max` describe the file furthest over its limit, or else nearest to it, which is listed first.

**Fields.** Added after the plan, by a later decision of the owner: each row of `trew report --json` with a word limit has the field `limit`, which gives the declared limit and each file's words, limit and reason.

The plan set the version to 0.4.0. The change kept 0.3.0, because no release was approved when it was built. The owner has since approved v0.4.0. Its release pull request moves the version and compliance.yml's `TREW_VERSION` together, so the tag's own commit runs v0.4.0.

```text
index.rs, entries.rs, adoption.rs -> limit.rs (new) -> judge.rs -> report/v3.rs
                git.rs, files.rs ---^                         \-> rows.rs
```

## Out of scope

- File patterns, other units, README limits, required files, source file length, forbidden text, and exceptions to other rules.
- The reason for a raised limit in the written report and on the page, because the schema has no field for it. The terminal prints it.
- A check that CLAUDE.md is the line `@AGENTS.md`, which /tasks/one-agentsmd-word-budget-applies-to-every-repository-from-th.md asked for. It is dropped: all nine CLAUDE.md files at the roots of crumbkit's repositories hold that line. Approving this plan closes that task.

### Later changes

1. crumbkit/standards gains the standard `repo-standards`: REPO-1 in the group `size`, its limit of 200 and an adoption guide.
2. crumbkit and starmap adopt it and delete their own check in the same pull request, which also puts the new job behind their required check.
3. Other repositories adopt it. crumbkit/board and crumbkit-ui shorten the file or record an exception that the owner accepts.

## Tests

### What the tests prove

- 200 words pass and 201 fail, at the root and in a folder.
- An exception admits its own path and no other.
- Each refusal above has an admitted twin.
- `--gate` exits with 1 for `failing` and `not_readable`, and 0 for `current` and `stale`.
- The report passes the v3 schema, and the contract test builds a page from it.

### What the tests do not prove

- That a reason is good, or that a ruleset requires the job.

## Lasting decisions

ADR 10: trew judges declared word limits, and reads an exception only to change one.
