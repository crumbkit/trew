# An adopted rule joins the concern group its standard names

The Board change of the same name holds the plan this file shortens. Its
title is kept because a change cannot be retitled; the behaviour is now
that an adopted rule joins the concern group its standard names, and
standards.toml gains no `rules` key.

## Problem

trew writes one group per rule, so `rust-standards/BASE-58` can never join
a concern row such as Language version. The decision behind this change:
every rule in every standard names a concern group from one shared list,
so an adopting repository gets the grouping with no work, and pages view
rules by standard or by group. This serves Board job 2, rules and
guardrails.

## Choices

- The shared list lives in a new public repository, crumbkit/standards,
  as `groups.toml` (`[[group]]` with `id` and `title`). trew holding it
  would make a checker own the vocabulary; a copy per standard would drift.
- Each profile table names a rule's group in a `Group` column after `ID`.
  crumbkit/standards ships `bin/rule-groups`, which prints `<id> <group>`
  for each row of a standard's profiles and fails on a missing or unknown
  group; each standard's CI runs it at a pinned commit.
- trew reads the standard. It embeds an index per standard,
  `crates/trew/standards/<standard>.toml` (rule id to group, with its
  source commit), and a copy of groups.toml, which `scripts/refresh-standards`
  writes with `rule-groups` from named commits. A per-binding group in each
  adoption map would be per-repository work that repositories could
  disagree on, and reading a checkout of the standard at run time would make
  every repository's CI fetch the standards. A new rule therefore reaches
  reports only after a trew release.

## Outcome

- An adopted rule's `groups` holds its standard, then its concern group,
  such as `/rules/groups/language-version` for `rust-standards/BASE-58`.
- The report lists each concern group with a member after the standard
  groups, titled from groups.toml; its counts and state include every
  member.
- A `[[group]]` named with a shared id is that concern group, so a supplied
  rule such as `language-version/go-version` shares the row with adopted
  rules. Its title comes from groups.toml; `trew validate` warns at another.
- trew reads `swift-standards/adoption/v1`.
- The report's shape does not change.
- No per-repository `rules` list: no need has shown up. A repository that
  wants a local rule in a concern row supplies it from a results file in
  that group.

## Order with other changes

1. The pin-rule splits of rust-standards, typescript-standards and
   swift-standards land first, as they are.
2. crumbkit/standards: groups.toml covering every rule of the three
   standards, and `rule-groups` with tests.
3. The three standards, in parallel: a group on every rule, and the CI
   step.
4. This trew change, indexing step 3's merge commits.
5. compliance-site's open change that names a joined row's member from
   another standard keeps its scope.

## Limits

- trew's index is older than the standard. Signal: `trew validate` warns
  that a bound rule is missing from the index, naming its commit. Next
  step: run scripts/refresh-standards and release trew.
- trew reports only bound rules. Signal: an absent Language version cell
  where a map does not bind BASE-58. Next step: bind it during the rollout.
- A repository with no standard, such as a Go one, has no adopted rule.
  Signal: an absent cell. Next step: supply the rule from a results file in
  `language-version`.
- One page draws one axis. Signal: `flightdeck::compliance::group_overlap`.
  Next step: one page config per axis.
- A standard names a group the list lacks. Signal: `rule-groups` fails the
  standard's CI. Next step: add the group to groups.toml first.

## Out of scope

Reporting profile rules a map does not bind, the rollout of standards.toml
to crumbkit repositories, requirement text for a group, and an axis
setting in compliance-site.

## UX, data and lifecycle

None. Pages pick an axis with their existing `one_row` config, trew stores
nothing, the report schema is unchanged, and nothing new holds state.

## Failure paths

| Step | What fails | State left | Recovery |
| --- | --- | --- | --- |
| Read an embedded index | malformed copy | none; a test fails | rerun the refresh |
| Look up a bound rule | missing from the index | report written; standard group only; warning | refresh the index |

## Consumers

compliance-site and flightdeck already read every entry of a rule's
`groups`. Inside trew, judge.rs, report/v3.rs, results.rs and
standards/adopt.rs read `Rule::group`.

## Tests

Written first and seen failing. Each refusal or warning has an admitted
twin.

- A bound adopted rule carries its standard group, then its concern group;
  its twin, missing from the index, carries only its standard group and
  `validate` warns.
- A concern group counts adopted and supplied members; one with no member
  is not listed.
- A `[[group]]` named with a shared id takes the shared title; another
  title warns, and the same or none does not.
- A swift-standards map is read; an unknown schema is still refused with
  `unknown_format`.
- Every index group exists in groups.toml, and each index names its source
  commit.
- A compliance-site contract case with
  `one_row = ["/rules/groups/language-version"]` draws an adopted rule and
  a supplied rule in one row.
