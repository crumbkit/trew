# trew reads a standard it does not ship from an index the repository commits

The Board change of the same name holds the full text of this plan. This copy leaves out its Failure paths and Docs and guide sections, which trew's docs now describe.

## Problem

trew reads only rust-, typescript- and swift-standards maps, each with an embedded rule-to-group index, and refuses any other with `trew::standards::unknown_format`, so each new standard needs a trew release. Decision /projects/compliance-site/decisions/20261204T1630Z-1781 chose option B: the repository commits the standard's index and names it in standards.toml.

## Outcome

- `[[adopt]]` gains an optional key `index`, a path from the repository's root, resolved like `file`: `[[adopt]] file = "example-standards.toml"` with `index = "standards/example-standards.toml"`.
- The index is TOML in the format trew already embeds: `standard`, `source`, `commit` and `groups_commit` (both 40 lowercase hex digits), and a `[rules]` table that maps each rule id to its concern group id, as crumbkit/standards' `bin/rule-groups` prints them. Unknown keys are refused. A new `scripts/write-index` writes one index from a clone of the standard and of crumbkit/standards at named commits; `scripts/refresh-standards` calls it for each built-in, so both paths write the same format.
- trew takes the map's standard from its `schema`, which must be `<standard>/adoption/v1`, with `<standard>` a rule-id word. With an `index`, any such standard is read with the shared `[[binding]]` reader; its rules are `<standard>/<id>` and join the concern groups the committed index names.
- The three built-ins are unchanged: their maps take no `index`, and trew uses its embedded index.
- `schemas/trew-standards-v1.schema.json` gains `index`; a new `schemas/trew-index-v1.schema.json` describes the index. The report's shape does not change.

## Refusals and warnings

Every refusal exits 1 from `trew validate`, `trew list` and `trew report`, as existing standards refusals do. Warnings never fail a run: `validate` prints them and lists them in `group_warnings`, and `report` prints them in its note.

| Case | Code | Kind |
| --- | --- | --- |
| The index does not exist | `trew::standards::index_missing` (new) | refuse |
| The index path is absolute, has `..` or resolves outside the root | `trew::standards::adopted_outside` | refuse |
| The index cannot be read | `trew::standards::unreadable` | refuse |
| The index is not TOML, has an unknown key, a bad commit or a non-word id | `trew::standards::index_invalid` (new) | refuse |
| A map's standard is neither built in nor given an `index` | `trew::standards::unknown_format` (message now names `index`) | refuse |
| The index's `standard` differs from the map's | `trew::standards::index_mismatch` (new) | refuse |
| An `index` on a map of a built-in standard, or an index whose `standard` is built in | `trew::standards::index_built_in` (new) | refuse |
| The standard's name is `local`, `groups` or a shared concern group id | `trew::standards::adopted_invalid` | refuse |
| A binding names a rule the index lacks | `trew::standards::not_indexed`, naming the index path and commit | warn; the rule is reported under its standard only |
| The index names a concern group trew's embedded list lacks | `trew::standards::unknown_concern` (new) | warn; the rule is reported under its standard only |

## Out of scope

Moving the built-ins onto committed indexes, writing a Ruby standard, fetching a standard at run time, and checking that `commit` exists.

## UX

None. trew is a command line; the change adds a key, codes and messages, and no screen.

## Data

None. trew stores nothing; it reads files the repository commits and writes the same report.

## Consumers

compliance-site reads the unchanged report; a new standard is one more `/rules/groups/<standard>` group, which it already draws. The reusable `.github/workflows/compliance.yml` runs the release its `TREW_VERSION` names, so callers need one trew release with this change, then none per standard. Inside trew: standards/adopt.rs, adoption.rs, concern.rs, file.rs, schemas.rs, trew-cli codes.rs. Searched: crates/, scripts/, .github/workflows/, docs/, compliance-site's report reader.

## Lifecycle

None. Nothing new holds state.

## Lasting decisions

ADR 6: a standard trew does not embed is read from an index the repository commits and names in `[[adopt]] index`; built-ins stay embedded until a need moves them.

## Limits

- A committed index can fall behind its standard. Signal: `not_indexed` naming the index and commit. Next step: run `scripts/write-index` at a newer commit.
- A new shared concern group needs a trew release. Signal: `unknown_concern`. Next step: refresh groups.toml and release trew.
- The index has no `schema` key. Signal: none until the format changes. Next step: a v2 adds one, and trew reads both.

## Tests

Written first and seen failing; each refusal has an admitted twin.

- End to end (crates/trew-cli/tests/cli/indexed_standard.rs): a fixture repository adopts `example-standards/adoption/v1` binding EX-1 and EX-2, with a two-rule index mapping them to `language-version` and `testing`. `trew validate` exits 0 with no warnings; `trew report` with a results file writes groups `example-standards`, `language-version` and `testing`, and EX-1 shares the Language version row with a supplied rule.
- One refusal test per code above, each with the twin that the corrected input validates.
- Warnings: a binding of EX-3 warns `not_indexed`, its twin does not; an index naming an unknown group warns `unknown_concern`, its twin does not.
- `scripts/write-index` output reads as a valid index; refresh-standards still writes byte-identical built-in indexes.
- Schema snapshots, the codes list and conventions goldens follow.

## What the tests prove

They prove trew reads a made-up standard end to end, refuses each bad index with its code, and keeps the built-ins' behaviour and embedded indexes unchanged.

## What the tests do not prove

They do not prove that a real Ruby standard's profiles pass `bin/rule-groups`, nor that compliance-site draws the new group beyond its existing contract test.
