# Secrets checks

A secrets check judges a repository's `secrets.toml`, the record of each
secret it uses or stores, against the secret names that its workflows and
Dependabot file use. A standard declares its checks in
`profiles/secrets.toml`, which write-index copies into the index
(`trew/index/v5`), and a repository adopts a check by binding its rule in
the adoption map. trew names no standard itself (ADR 7, ADR 13).

```toml
[[secrets]]
rule = "REPO-10"
check = "records"
exempt = ["GITHUB_TOKEN"]

[[secrets]]
rule = "REPO-11"
check = "rotation"
```

| `check` | What it requires |
| --- | --- |
| `records` | Every name that a file below uses, apart from the names in `exempt`, has a record, and the record's `read_by` lists each file that uses it. Every record has the keys a full record needs. No file hides which names it uses. |
| `rotation` | Every full record of a secret whose `access` is not `none` sets `rotate_days` and names, in `rotate`, a file that git tracks: one in git's index, so a script that was never added fails. |

An index holds at most one check of each kind, each of a rule of its
`[rules]` that has no pin, no limit and no Dependabot check. Only a
`records` check takes `exempt`.

## The record

`secrets.toml` sits at the repository's root, and its schema is
`schemas/trew-secrets-v1.schema.json`. It never holds a value.

```toml
schema = "trew/secrets/v1"

[[secret]]
name = "EXAMPLE_TOKEN"
reason = "The release job publishes with it. Without it no release is published."

[secret.scope]
access = "Publish packages of acme/widgets."
stores = ["github/acme/widgets/actions"]  # github/<owner>[/<repo>]/<actions|dependabot|env/NAME>
visible_to = ["widgets"]
read_by = [".github/workflows/release.yml"]

[secret.lifecycle]
owner = "organisation owner"              # a role
source = "The package registry's token page"
expires = "2027-06-30"                    # or "never"
rotate_days = 180
rotate = "scripts/rotate-example-token"   # also creates it
person_step = "Create the token: the registry has no API for it."
revoke = "Delete the token on the registry's token page."
remove_when = "No job publishes packages."
```

A full record needs `reason`, every key of `[secret.scope]`, and `owner`,
`source`, `expires`, `revoke` and `remove_when` of `[secret.lifecycle]`.
`rotate_days` and `rotate` are needed unless `access = "none"`, which
marks a confidential value that gives no access. Without `person_step`,
rotation needs no person.

When repositories share a secret, one of them holds the full record and
the others give only `name`, `read_by` and `record`, the repository that
holds it:

```toml
[[secret]]
name = "EXAMPLE_TOKEN"
read_by = [".github/workflows/release.yml"]
record = "acme/tools"
```

`record` names another repository: `records` fails a record that names
the repository's own `repository` from standards.toml.

trew compares names without case, as GitHub does. A repository that uses
no secret needs no `secrets.toml`, and both checks pass without it.

## What trew reads

trew reads the YAML of each workflow that git tracks in
`.github/workflows`, and `.github/dependabot.yml` or `.yaml`, so a comment
never counts. A secret is used inside an expression, `${{ ... }}`, or in
an `if`, as `secrets.NAME` or `secrets['NAME']`. These fail `records`,
because they hide which names a file reads:

- `secrets: inherit` in a job that calls a reusable workflow;
- any other mention of the `secrets` context, such as `toJSON(secrets)`,
  `secrets.*` or a computed name such as `secrets[format(...)]`.

A workflow whose only trigger is `workflow_call` receives the names that
its `on.workflow_call.secrets` declares. Those count in the caller, which
passes each one by name, so the caller's record lists the caller.

trew reads no network and no environment, and never a secret's value. It
cannot see which secrets are set on GitHub or elsewhere, whether a record
is true, whether a rotation script works, or a secret read outside these
files, such as by a script that a workflow runs. A scheduled audit that
reads GitHub covers what is set.

trew does not follow `record`: it does not check that the named repository
exists or holds a full record of the secret, and `rotation` does not judge
a record that has `record`. The weekly audit of the standards repository
checks that each pointer's target holds a full record of that name.

## States

| State | When |
| --- | --- |
| `current` | The check holds. |
| `failing` | A used name has no record, a record leaves out a file that uses it or a key it needs, a name is recorded twice, a record points to its own repository, a file hides its names, or `rotate` names a file git does not track. The row names each fault, up to 20. |
| `not_readable`, `trew::secrets::unreadable` | `secrets.toml` is not TOML, its `schema` is not `trew/secrets/v1`, or it has an unknown key or a value of the wrong type; or a workflow or the Dependabot file is not YAML that trew reads. |
| `not_readable`, `trew::secrets::unlisted` | git cannot list the files, as outside a git checkout. |

A results file that gives a rule with a secrets check is refused with
`trew::results::duplicate_id`.

trew 0.6.2 and older refuse a `trew/index/v5` index. A repository moves
the commit it calls compliance.yml at to that of the tag v0.7.0 or a newer
one in the pull request that writes its index again.
