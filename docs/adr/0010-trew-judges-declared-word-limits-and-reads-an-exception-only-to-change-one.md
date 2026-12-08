# 10. trew judges declared word limits, and reads an exception only to change one

Status: accepted.

## Decision

A word limit is data, as a version pin is (ADR 7). It names a rule, one file
name and the most words each file of that name may hold. A standard
declares it in `profiles/limits.toml`, which `scripts/write-index` copies
into the index, and a repository may declare its own in a `[[group]]`.
`trew report` counts the words and judges the rule.

A repository changes a shared limit with an `[[exception]]` of its adoption
map that sets `max_words`, names each file and gives a reason. trew reads no
other exception.

`trew report --gate` exits with 1 when a rule is failing or not readable.
Without it, the exit code does not follow the rules.

## Why

Three repositories each carried their own code for the same limit, and the
others had no check. A limit in the standard's index reaches every
repository that binds its rule, with no new code.

Adoption maps already record a departure as an `[[exception]]` with a
reason, so a second place for the same fact could disagree with it. The
other exceptions describe departures that trew cannot judge.

A limit that matches no file is not readable. If it passed, renaming the
file would turn the check off.

A pull request has no results for the rules that only main judges, and
those rules are stale there. `--gate` therefore passes a stale rule.

## What it rules out

- A pattern or a folder in `files`, and any unit other than words.
- An exception that changes a pin, or that excuses a rule without a number.
- A limit in a `[[group]]` that replaces a shared one. Both must hold.
- The reason for a changed limit in the written report, whose schema has no
  field for it. The terminal prints it.
