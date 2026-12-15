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

A `not_reported` rule makes its groups stale, as a stale review does.
`trew report` prints it with the lines that account for it. An opted-out
or not-applicable rule never makes a group passing.

A `trew/index/v2` index names no profile, so trew warns
`trew::standards::index_v2` and reports only the declared rules of that
standard. Write the index again with `scripts/write-index`.

The report is `trew/compliance-report/v1`, whose schema is
`schemas/trew-compliance-report-v1.schema.json` (ADR 11).
