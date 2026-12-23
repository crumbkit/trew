# 13. trew judges secret records against the names workflows use

Status: accepted.

## Decision

A repository records each secret it uses or stores in `secrets.toml`, of
the format `trew/secrets/v1`, whose JSON Schema trew publishes. A record
gives the secret's reason, its scope and its lifecycle, and never its
value. A record of a shared secret names the repository that holds the
full record, and may not name its own repository.

A standard declares secrets checks in `profiles/secrets.toml`, which
`scripts/write-index` copies into the index, which becomes
`trew/index/v5`. `trew report` judges two kinds of check. `records`
compares the names that the workflows and the Dependabot file use with the
records, and fails a use that hides which names it reads: `secrets:
inherit`, any other mention of the `secrets` context, and a computed name.
`rotation` requires every record of a secret that gives access to set how
often it is replaced and to name a file in git's index that replaces it.

trew parses the YAML with serde-saphyr, as the Dependabot checks do, and
reads names only inside expressions. A name that a workflow run only by
`workflow_call` receives counts in its caller.

## Why

The owner's rule of 16 December 2026 requires a record of every secret
with its reason, scope and lifecycle, and automatic rotation where the
provider allows it. A pull request is where a new use appears, so the
check runs there, without a network, like trew's other checks.

A use that hides its names would let a workflow read a secret that no
record lists, so it fails rather than passes. Reading the YAML, and not
the lines, keeps a comment from counting.

The list of exempt names, such as `GITHUB_TOKEN`, is the standard's data,
so trew names no platform credential itself, as ADR 7 asks.

## What it rules out

- Reading what is set on GitHub or in a cloud account. A scheduled audit
  with its own sign-in does that.
- Judging whether a record is true, whether a rotation script works, or
  whether a rotation is late.
- Following a pointer record. trew does not check that the repository it
  names holds a full record, and `rotation` does not judge a pointer
  record. The weekly audit of the standards repository checks that each
  pointer's target holds a full record of that name.
- Reading secrets that scripts, actions or other files read.
- A record of a secret's value, in any form.
