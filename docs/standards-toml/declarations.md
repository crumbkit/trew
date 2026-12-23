# Opt-outs, rules that do not apply, and rules nothing accounts for

A `trew/standards/v2` file can say why the repository does not meet a rule
of an adopted profile. trew's report then gives every rule of every
adopted profile a result, so the compliance page can tell a decision from
a gap. `trew/standards/v1` has neither table, and trew still reads it.

## `[[opt_out]]` and `[[not_applicable]]`

```toml
schema = "trew/standards/v2"

[[opt_out]]
rule = "rust-standards/DUR-1"
reason = "The job history is an append-only JSON Lines file, which a rename cannot append to."
link = "https://github.com/acme/widgets/issues/12"

[[not_applicable]]
rule = "rust-standards/BASE-24"
reason = "No code holds a secret."
```

`[[opt_out]]` records that the repository decided not to meet the rule.
`[[not_applicable]]` records that the rule's subject is missing, where trew
cannot tell by itself. Both take the same keys.

| Key | Holds |
| --- | --- |
| `rule` | The rule's full name, `<standard>/<id>`, a rule of a profile that an adopted map adopts. |
| `reason` | Why, from 1 to 1,000 characters. The compliance page shows it. |
| `link` | Optional. A decision or an issue, as an https address. |

| Code | When |
| --- | --- |
| `trew::standards::unknown_rule` | The rule's standard is not adopted, its index lacks the rule, or the rule is in a profile that no map adopts. |
| `trew::standards::invalid` | The reason is blank or longer than 1,000 characters, the link is not an https address, or a `trew/standards/v1` file declares. |
| `trew::standards::declared_twice` | A map binds the rule, or another entry already names it. |

## What the report gives each rule

The map's `profiles` name the profiles it adopts. A map without
`profiles` adopts every rule of its index. For each rule of a
`trew/index/v3` index that no binding names, the report's result is:

| Result | When | `declared_by` |
| --- | --- | --- |
| `opted_out` | `[[opt_out]]` names it. | `standards.toml` |
| `not_applicable` | `[[not_applicable]]` names it. | `standards.toml` |
| `not_applicable` | Its profile is not adopted. The reason is "The map adopts no `<profile>` profile." | `profile` |
| `not_reported` | Nothing accounts for it. | null |

A rule with one of these results is listed in its groups and counted by
its result, but it does not change a group's state. A group whose measured
rules all pass stays `passing` beside a `not_reported` rule, and a group
with only such rules and no suite is `not_reached`.

`trew report` prints each `not_reported` rule on one line:

```text
not_reported    example-standards/EX-3   no binding, [[opt_out]] or [[not_applicable]] entry names it
```

and its closing note says once what to do: "Bind each not_reported rule in
its adoption map, or name it in [[opt_out]] or [[not_applicable]] in
standards.toml with a reason."

trew v0.4.0 and older refuse a `trew/standards/v2` file and a
`trew/index/v3` index. A repository that calls trew's compliance.yml moves
the workflow's commit to that of the tag v0.5.0 or a newer one in the pull
request that adds its first declaration or writes its indexes again.

A `trew/index/v2` index names no profile, so trew warns
`trew::standards::index_v2` and reports only the declared rules of that
standard. Write the index again with `scripts/write-index`.

The report is `trew/compliance-report/v1`, whose schema is
`schemas/trew-compliance-report-v1.schema.json` (ADR 11). It also names
the version of each adopted standard, as
[standard-versions.md](standard-versions.md) describes.
