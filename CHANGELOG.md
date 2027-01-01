# Changelog

## Unreleased

- Breaking: `trew` is rewritten as a pull-based declarative standards scanner (`trew matrix`, `trew check`, `trew facts`). One central `standards.toml` evaluates real repository files (`toml_key`, `json_key`, `cargo_lock`, `baseline_toml`, `file`, `glob_count`, `cmd`) from working trees or `--git-ref`, with optional local or central waivers. Target repositories need zero compliance files, adoption maps, committed indexes, or cron CI jobs.
- Added `trew matrix --html` to emit a single self-contained HTML matrix page (zero external assets, light/dark OKLCH palette, inline filter and cell inspector), replacing `compliance-site`.
- Removed the push-based adoption-map/index/review/results model, reusable `compliance.yml` workflow, `scripts/write-index`, and 25k+ lines of self-compliance ceremony.

## 0.11.0

- `trew report` takes `--limit` and `--all`. Its text opens with a line
  that counts the rules in each state, lists only the rules that need
  attention, at most 17, and ends with a line that names `--all`, which
  prints every rule. The note that counted the rules by state is gone.
  `--json` prints `trew/report/v3`, which adds `summary`, the same counts,
  and keeps up to 1,000 rules; `--out` and `--gate` read every rule.
- The crumbkit crates move to 0.10.0, and trew's adoption map and its
  crumbkit index name 0.10.0. `trew commands list` prints one row per
  command group, and `trew schemas list` one id per line, without the
  exit-codes note or the `Next:` step;
  `trew commands list --all` and `trew schemas list --long` print the full
  tables. `trew self usage` takes `--limit` and `--all`. Without either,
  its text prints at most 20 rows and its `--json` at most 25.
- Without `--limit` or `--all`, the text of `trew list` prints at most 20
  rows, where it printed 100, and the text of `trew self runs list` and
  `trew self figures list` at most 20, where it printed 25. `--json` holds as
  many rows as before.
- At a terminal, a failure's `error:` label and each failing rule of
  `trew report --gate` are bold red, and the commands under `Next:` are
  bold. When `--gate` leaves rows out, its note counts `the rules fetched`.

## 0.10.0

- Test code may call the methods that clippy.toml refuses with no
  exception, as BASE-5 at crumbkit/rust-standards 1fe58c69 allows; production
  code keeps its 8 exceptions.
- `trew ci cost --jobs <FILE|->` reads an export of GitHub Actions jobs and
  prints, for each check, its runner hours and the commits where it alone
  failed and a later commit passed it. DOCS.md gives the export recipe.
- `trew ci minutes --jobs <FILE|-> --check <CHECK>` reads the same export
  and prints each pull request commit's test minutes, its rerun minutes and
  the median of the newest 20 commits whose checks passed.
- The crumbkit crates move to 0.9.3, and trew's adoption map and its
  crumbkit index name 0.9.3. trew reads the clock through crumbkit-clock:
  the time a report carries and each git deadline come from it.
- When `git status` fails, trew's report gives the repository's commit and
  its time as null, as it does outside git, and no longer reports the tree as
  matching the commit.
- The crumbkit crates move to 0.9.2, and trew's adoption map and its
  crumbkit index name 0.9.2. trew runs git through crumbkit-process's Git
  runner, so most of git's and ssh's password questions fail at once, and
  git output past its limit counts as failed even when git exited with 0.
  git takes no index lock, and a flood of standard error no longer stops it.
- trew's rust-standards index is `trew/index/v5` at rust-standards 7ad4ffe, so
  trew's own report lists every rule of the profiles it adopts, BASE-59 and
  BASE-60 among them.
- A pull request to trew fails when it adds a source file over 400 lines,
  takes one past 400, or grows one already over 400 (REPO-12). trew's
  repo-standards index is `trew/index/v5` at crumbkit/standards b32c7266.
- trew's lane moves to rust-standards 7ad4ffe, whose `debug profile` and
  `rebuild` steps check BASE-59 and BASE-60, and development and test builds
  keep line tables only.
- trew's own CI calls compliance.yml of v0.9.0, so trew's report lists the
  version of each standard it adopts. The skill and the guide name v0.9.0 as
  the release to pin.
- The crumbkit crates move to 0.9.0. trew's adoption map and its index
  name crumbkit 0.9.0, the index is `trew/index/v5`, and the map binds
  crumbkit's process-start rule, KIT-9, which the `lane` job judges.
  trew's help, documents, failures and recoveries stay the same.
- A failure of `trew validate`, `trew list`, `trew report` or `trew results
  from-jobs` that names a file carries it in the JSON field `file`. A
  missing standards.toml also carries the run's directory in `dir`, and a
  report that `--out` cannot write carries the file it tried to replace in
  `target`. The text output is unchanged.
- crates/trew-cli/tests/released holds the schemas of the last release,
  which the released shape check compares each document's schema with.
- The reusable workflow `.github/workflows/compliance.yml` still runs trew
  v0.9.0: it runs no command this release adds, and no report schema
  changes.

## 0.9.0

- The constants `trew::STANDARDS_SCHEMA` and `trew::STARTER` have named
  `trew/standards/v3` since 0.8.0, and trew 0.7.0 and older refuse a file
  written from them.
- trew's own CI reports through the reusable compliance.yml at v0.8.0
  with GitHub's `needs`, on main and, with `gate: true`, on each pull
  request. Its standards.toml is `trew/standards/v3` with a `[[job]]` for
  each lane, and scripts/compliance-results.sh is gone. A new CI job
  checks the report compliance.yml uploads from `needs` on each pull
  request against the report the checkout's trew writes.
- The report `trew report --out` writes has a new list, `standards`: each
  adopted standard with its `source` repository, `version` and `commit`,
  from the adoption map's `standards` key, or the index's `commit` when
  the map has no such key. A part trew cannot read is null. The id stays
  `trew/compliance-report/v1`, and the schema does not require the list,
  so the reports of older releases still meet it. A program that validates
  with an older copy of the schema takes the new one first (ADR 14).
  docs/standards-toml/standard-versions.md describes it. The library has
  the same list as `Standards::pinned`, of `PinnedStandard`.
- The reusable workflow `.github/workflows/compliance.yml` now runs trew
  v0.9.0, so the report it uploads has the `standards` list.

## 0.8.0

- standards.toml `trew/standards/v3` adds `[[job]]`: a CI job, by its id
  in the workflow, and each rule and suite case its result judges.
  `trew validate` refuses an id that is neither a declared rule nor a
  case of a suite (`trew::standards::unknown_rule`), a rule that
  `trew report` judges itself, an id listed twice and a name that is not
  a job id (`trew::standards::invalid`), and two entries of one name
  (`trew::standards::duplicate_id`). A `v2` or `v1` file that holds
  `[[job]]` is refused, and both still read without one.
  `schemas/trew-standards-v3.schema.json` is the new schema.
- `trew results from-jobs --needs <file>` reads GitHub Actions'
  `toJSON(needs)`, or standard input with `-`, and prints the
  `trew/results/v1` file of each rule and case the jobs judge: `success`
  passes, `failure` fails, and `cancelled`, `skipped` and `abandoned` are
  `not_run` with the code `trew::lanes::<result>`. A rule two jobs judge
  passes only when both pass. A job of `needs` without a `[[job]]`, a
  `[[job]]` that `needs` does not name, a job named twice and an unknown
  result are refused with `trew::jobs::<reason>` and exit code 1.
  docs/standards-toml/jobs.md describes it. It replaces the
  compliance-results.sh script each crumbkit repository copies; a golden
  test runs the nine copies against it.
- The reusable compliance.yml takes a `needs` input, the caller's
  `toJSON(needs)`, and reports with the results `trew results from-jobs`
  writes from it. It reaches the shell only through an environment
  variable. It needs the commit of the tag v0.8.0 or of a newer one.
- The starter standards.toml that trew prints when a repository has none
  now writes `trew/standards/v3`.
- The agent skill, README.md and the guide describe
  `trew/standards/v3`, `[[job]]` and its refusals, and
  `trew results from-jobs --needs <file>`, with its results, its
  `trew::lanes::<result>` code and its refusals. They also show how a
  caller passes `needs: ${{ toJSON(needs) }}` to compliance.yml. The
  skill's new step 6 tells an agent to delete a copied
  compliance-results.sh once `[[job]]` entries replace it. The guide is
  now a folder: docs/guide/index.md, with results.md and the new jobs.md
  beside it.
- The reusable workflow `.github/workflows/compliance.yml` now runs trew
  v0.8.0.

## 0.7.0

- A repository can record its secrets in `secrets.toml`
  (`trew/secrets/v1`): each secret's reason, scope and lifecycle, never
  its value. `schemas/trew-secrets-v1.schema.json` is its schema, and
  `docs/standards-toml/secrets.md` describes it.
- A standard's index (`trew/index/v5`) can declare secrets checks, which
  scripts/write-index copies from the standard's `profiles/secrets.toml`.
  `trew report` judges a `records` check against the names that the
  workflows and the Dependabot file use: each used name needs a record
  that lists the file, each record needs its keys, and `secrets: inherit`,
  `toJSON(secrets)` and computed names fail. A `rotation` check needs
  every record of a secret that gives access to set `rotate_days` and to
  name a file in git's index in `rotate` (ADR 13). trew reads no network
  and never a secret's value.
- A `records` check fails a pointer record whose `record` names the
  repository itself. trew does not follow `record` to the other
  repository, and a `rotation` check does not judge a pointer record.
- trew 0.6.2 refuses a `trew/index/v5` index, so a repository moves the
  commit it calls compliance.yml at to that of the tag v0.7.0 or a newer
  one in the pull request that writes its index again. trew still reads
  `trew/index/v4`, `v3` and `v2`.
- trew keeps a usage log: each run appends one line to
  `trew/usage.jsonl` in the state directory, such as
  `~/.local/state/trew/usage.jsonl`. A line holds the command, the names
  of its flags, the exit code and timings, never an argument's value.
  `TREW_USAGE_LOG=off` turns it off. The README says what a line holds.
- `trew self usage`, `trew self runs list`, `trew self runs export` and
  `trew self figures list` read the usage log back.
- trew takes crumbkit 0.6.16 and adopts its crumbkit-usage profile. The
  map binds KIT-8, KIT-USE-1 and KIT-USE-2, and rust-standards.toml drops
  its CLI-7 exception, because rust-standards withdrew CLI-7.
- A `[[review]]` that names an undeclared rule is refused with
  `trew::standards::unknown_rule` and a message that says to name the rule
  by its full name, such as `local/readme`. The message used to tell the
  caller to name a rule as `trew list` prints it, but `trew list` reads the
  same refused standards.toml and fails with the same code.
- The reusable workflow `.github/workflows/compliance.yml` now runs trew
  v0.7.0.

## 0.6.2

- trew refuses a path of standards.toml, such as a layout folder, an
  adopted file or the file of a `[[group.pin]]`, that holds a control or
  invisible character, such as a line feed or a soft hyphen, with
  `trew::standards::invalid`. The error names the setting and shows the
  character as a code. A path still takes spaces, letters of any script
  and the zero-width joiner and non-joiner.
- The text output shows a control or invisible character of any other path,
  and of a rule's text, as a code, such as `\n` or `\u{200b}`. `--json` and
  the written report hold each value as it is.
- The library's `Found` and `Judged` have `lines`, the lines of a failure's
  output that trew wrote itself, and `Counted::lines` gives the lines of its
  text.
- The reusable workflow `.github/workflows/compliance.yml` now runs trew
  v0.6.2.

## 0.6.1

- An adoption map may now bind the same rule more than once, for example
  with one `[[binding]]` for each module that owns part of the rule. trew
  0.6.0 refused the second binding with `trew::standards::duplicate_id`.

  trew treats all bindings of a rule as one rule:

  - The rule's text is the notes of its bindings, joined with spaces in map
    order. For a binding without a note, trew uses the sentence that names
    its owners.
  - The rule's check is the checks of all its bindings, joined with `; `.

  Two different maps still cannot adopt the same rule: trew refuses that
  with `trew::standards::duplicate_id`.
- The reusable workflow `.github/workflows/compliance.yml` now runs trew
  v0.6.1.

## 0.6.0

- A standard's index (`trew/index/v4`) can declare Dependabot checks and a
  list of package ecosystems, which scripts/write-index copies from the
  standard's `profiles/dependabot.toml`. `trew report` judges each check
  against `.github/dependabot.yml` and the files git tracks: an entry for
  every implied ecosystem and folder, the declared schedule, cooldown and
  one version group in every entry, and a security-updates group in every
  entry of an ecosystem with security updates (ADR 12).
  `schemas/trew-index-v4.schema.json` is the index's schema, and
  `docs/standards-toml/dependabot.md` describes the checks.
- A Dependabot check is `not_readable` with `trew::dependabot::unreadable`
  when `.github/dependabot.yml` is not YAML that trew reads, such as a file
  with a tab in its indentation, a key given twice or a value of the wrong
  type.
- A Dependabot ecosystems check is `not_readable` with
  `trew::dependabot::unlisted` when git cannot list the repository's files,
  as outside a git checkout.
- A results file that gives a rule with a Dependabot check is refused with
  `trew::results::duplicate_id`, because trew judges that rule itself.
- An adoption map's `[[exception]]` with `paths` and no `max_words` leaves
  those paths out of a Dependabot ecosystems check, and needs a reason.
- trew 0.5.0 refuses a `trew/index/v4` index, so a repository moves the
  commit it calls compliance.yml at to that of the tag v0.6.0 or a newer
  one in the pull request that writes its index again. trew still reads
  `trew/index/v3` and `v2`.
- trew reads YAML with serde-saphyr 3.1.0.
- The reusable workflow `.github/workflows/compliance.yml` runs trew
  v0.6.0.

## 0.5.0

- `trew report --out` writes `trew/compliance-report/v1`, which
  compliance-site 0.3 reads. It is `rules/report/v3` with three more
  results for a rule of an adopted standard that no binding measures,
  `opted_out`, `not_applicable` and `not_reported`, and each rule's
  `reason`, `link` and `declared_by` (ADR 11). compliance-site 0.2 refuses
  it, so a repository moves both together.
  `schemas/trew-compliance-report-v1.schema.json` is its schema.
- trew v0.4.0 refuses a `trew/standards/v2` file and a `trew/index/v3`
  index, so a repository moves the commit it calls compliance.yml at to
  that of the tag v0.5.0 or a newer one in the pull request that adds its
  first `[[opt_out]]` or `[[not_applicable]]`, or writes its indexes again.
- The written report follows Board 0.1.12's `rules/report/v3` schema: each
  rule has `lacking: []`, each rule's `omitted` and each group's `counts`
  have `lacking: 0`. trew has no contains checker, so they stay empty.
- `trew report --json` prints its rows as `trew/report/v2`, because they
  gain the states `not_reported`, `opted_out` and `not_applicable` and a row
  for each rule that no binding measures. `trew schemas show trew/report/v2`
  prints the schema, and `schemas/trew-report-v2.schema.json` holds it.
  trew no longer prints `trew/report/v1`; `schemas/trew-report-v1.schema.json`
  keeps its schema as trew 0.4.0 printed it.
- standards.toml `trew/standards/v2` adds `[[opt_out]]` and
  `[[not_applicable]]`, each with `rule`, `reason` and an optional `link`.
  trew refuses a rule outside the adopted profiles with
  `trew::standards::unknown_rule`, a blank or long reason or a link that is
  not https with `trew::standards::invalid`, and a rule that a map binds or
  that is declared twice with the new code
  `trew::standards::declared_twice`. trew still reads
  `trew/standards/v1`.
- An index is `trew/index/v3`, whose rules give `{ group, profile }`, and
  `scripts/write-index` writes it. trew reads an adoption map's `profiles`.
  A rule of a profile the map does not adopt is `not_applicable`, and a rule
  of an adopted profile that nothing accounts for is `not_reported`. A
  `not_reported` rule is listed in its groups and counted by its result, but
  it does not change a group's state. trew still reads a `trew/index/v2` index, with the
  warning `trew::standards::index_v2`, and reports no rule of it as
  `not_reported`.
- `trew report` prints the states `not_reported`, `opted_out` and
  `not_applicable`. None of them changes the exit code of `--gate`. Each
  `not_reported` rule prints on one line, and the closing note says once:
  "Bind each not_reported rule in its adoption map, or name it in
  [[opt_out]] or [[not_applicable]] in standards.toml with a reason."
- In the library, `trew_compliance_report_v1` writes the report, and
  `rules_report_v3` is deprecated: it leaves out each rule that no binding
  measures. `Standards` holds `unbound`, the new `Unbound`, `Stance`,
  `Declaration` and `DeclaredBy` describe those rules, and `Verdict` and
  `Basis` have variants for them.
- The reusable workflow `.github/workflows/compliance.yml` runs trew
  v0.5.0.
- trew's contract test builds compliance-site at the merge of
  crumbkit/compliance-site#33, which reads `trew/compliance-report/v1`, and
  writes its config with the schema `compliance-site/config/v1`, the name
  compliance-site 0.2.0 gave `flightdeck/compliance-config/v1`.
  `schemas/rules-report-v3.schema.json` is Board 0.1.12's copy.
- trew adopts crumbkit/standards' repo-standards, and a `standards` job on
  each pull request calls compliance.yml at the v0.4.0 release with
  `gate: true`, so REPO-1 fails a pull request whose AGENTS.md holds more
  than 200 words.

## 0.4.0

- `trew report` judges word limits. A limit names a rule, one file name and
  `max_words`, and covers every file of that name that git tracks or would
  add. A standard declares it in `profiles/limits.toml`, which
  `scripts/write-index` copies into the index as `[[limit]]`, and a
  repository declares its own as `[[group.limit]]` (ADR 10). A rule fails
  when a file is over its limit. It is not readable when no file has the
  name (`trew::limits::no_file`), git cannot list the files
  (`trew::limits::unlisted`) or a file cannot be counted
  (`trew::limits::unreadable`). trew v0.3.0 refuses `[[limit]]` as an
  unknown key, so a repository moves the commit it calls compliance.yml at
  to that of the tag v0.4.0 or a newer one in the pull request that adds its
  first limit.
- An `[[exception]]` of an adoption map that sets `max_words` replaces a
  shared limit for the files in its `paths`. It must give a `reason`, which
  `trew report` prints. trew refuses a malformed one with
  `trew::standards::adopted_invalid` and reads no other exception.
- `trew report --gate` exits with 1 when a rule is `failing` or
  `not_readable`. A `stale` rule does not change the exit code.
- The reusable workflow `.github/workflows/compliance.yml` takes the input
  `gate`, which runs `trew report --gate` and uploads no report. The
  workflow runs trew v0.4.0.
- Each row of `trew report --json` whose rule has a word limit has the field
  `limit`: the declared `max_words`; each counted file with its words, its
  own limit and the reason for an exception; each file that could not be
  counted; and the code when the rule is not readable.
- `trew report --json` prints every field of each row, so every row also has
  `check` and `days_left`, which took `--full` before. `--full` and `--long`
  add nothing to `trew report --json`, and trew says so in a note on
  standard error. Standard output holds the same JSON with or without them.
  The help of `trew report` no longer lists `--full`, which trew still
  accepts with `--json`.
- The report fills `checker`, `used`, `max`, `files` and `over` for a rule
  with a word limit, so a compliance page shows it in its measured section.
- In the library, `judge_limits` judges the limits, `Rule` holds `limit`,
  and `Found` and `Judged` hold the `Counted` and `Uncounted` files.

## 0.3.0

- standards.toml may declare a `[[suite]]`: a name, the groups that count
  it and its cases, which a results file gives as `<suite>/<case>`. `trew
  report --out` writes each suite as `/suites/<repository>-<name>` with one
  outcome: failed when a case failed, naming each failed case and no script
  output; passed when every case passed; and otherwise no run, with the
  code of the case that did not run. Each group counts its suites, and a
  failed suite, or one with no run, changes the group's state (ADR 9).
  trew v0.2.0 refuses `[[suite]]` as an unknown key, so a repository moves
  the commit it calls compliance.yml at in the pull request that adds its
  first suite.
- A malformed suite is refused with `trew::standards::invalid`, a name
  already taken with `trew::standards::duplicate_id`, and a group that no
  index titles and no `[[group]]` declares with the new
  `trew::standards::unknown_group`.
- The report's `board.rules_commit` is the crumbkit/standards commit that
  every committed index names in `groups_commit`, when `set` is
  `crumbkit/standards`. Indexes that name different commits leave it null
  and warn `trew::standards::mixed_commits`, naming each index and its
  commit.
- In the library, `rules_report_v3` also takes the judged suites, which
  `judge_suites` returns, and `Standards` holds `suites` and `set_commit`.
- The reusable workflow `.github/workflows/compliance.yml` runs trew
  v0.3.0.
- trew's own report holds the suite `gates`, whose cases are CI's `lane`
  and `contract` jobs, and names the commit of crumbkit/standards that both
  its indexes were written from.
- trew takes crumbkit 0.6.5, and trew's own report holds the rules of
  crumbkit's standard that trew adopts in crumbkit-standards.toml. CI's
  `lane` job judges KIT-2, KIT-4, KIT-5, KIT-6, KIT-7, KIT-DUR-1,
  KIT-DUR-2 and KIT-PROC-1, and a dated review in standards.toml judges
  KIT-1 and KIT-3 (ADR 8).
- `scripts/write-index` stops with 2 and names the crumbkit/standards
  commit when that commit lacks `groups.toml` or `bin/rule-groups`. Before,
  a missing `groups.toml` stopped with awk's error, and a missing
  `bin/rule-groups` was reported as a refusal of the standard's commit.

## 0.2.0

- trew names no language and no standard. Every standard reaches it
  through the index the adopting repository commits and names in
  `[[adopt]] index`; the map's `schema` is `<standard>/adoption/v1`
  (ADR 6, ADR 7). trew no longer embeds the rust-, typescript- and
  swift-standards indexes or crumbkit/standards' groups.toml, and
  `scripts/refresh-standards` is gone.
- The index is `trew/index/v2` (`schemas/trew-index-v2.schema.json`):
  `schema`, `standard`, `source`, `commit`, `groups_commit`, a `[groups]`
  table of each concern group's title, a `[rules]` table of each rule's
  concern group, and the standard's `[[pin]]` entries.
  `scripts/write-index` writes it, copying the pins from the standard's
  `profiles/pins.toml`, and clones both repositories itself when given no
  folder. trew refuses a v1 index and a malformed one
  (`trew::standards::index_invalid`), a missing one (`index_missing`),
  and one of another standard or a second index of one standard
  (`index_mismatch`).
- `trew report` judges version pins itself. A pin names a rule, a file
  (read in the adoption map's folder), a TOML `key`, the first `line`
  and/or a line `prefix`, and the release's shape (`x.y.z`, `x.y` or
  `x.y[.z]`, optionally led by bracketed letters such as `[v]`). A rule
  passes only when all its pins hold, and a failing row names each file.
  A `[[group]]` may declare `[[group.pin]]` entries for its own rules. A
  results file that also gives a pinned rule is refused with
  `trew::results::duplicate_id`.
- A key pin parses the file as TOML, where v0.1.0's
  `scripts/language-version.sh` matched lines, so some files read
  differently. A `channel` outside `[toolchain]`, a file that is invalid
  TOML elsewhere, a byte order mark and a file that is not UTF-8 passed
  the script and fail now; a `channel` in an inline table, a dotted key,
  an escaped string and a triple-quoted string failed the script and pass
  now.
- Every pin reads its whole file as UTF-8. v0.1.0's script read only the
  first line of each file it checked by line, so a file with bytes that are
  not UTF-8 after that line passed the script and fails now.
- The rule `language-version/go-version` is no longer judged anywhere,
  because no index declares a pin for it. A repository that passed it to
  the v0.1.0 workflow loses that row when it moves to v0.2.0.
- `scripts/write-index` reads a standard's `profiles/pins.toml` as TOML,
  with python3's tomllib as the standards' own pin check does, and writes
  each pin again as a plain `[[pin]]` table. It refuses, naming the cause,
  a file that is not TOML, holds no pin, or holds a key other than `pin`,
  so it never writes an index that silently lacks a pin.
- A map with no `index` is read under its standard only, with no concern
  group and no pin, and warns `trew::standards::index_absent`. Two
  indexes that title one concern group differently warn
  `trew::standards::group_title`, and the first wins.
  `trew::standards::unknown_concern` and `trew::standards::index_built_in`
  are gone.
- `scripts/language-version.sh` is deleted, and the reusable workflow
  `.github/workflows/compliance.yml` runs trew v0.2.0 and has no
  `language-version` input. A repository that has not moved keeps
  calling the workflow at an older commit, which still downloads v0.1.0
  and its script.
- trew's own report on main holds `rust-standards/BASE-58`, which its
  CI's `compliance` job judges with the trew it builds, from the pin in
  trew's own index, `standards/rust-standards.toml`.

## 0.1.0

- Each `v*` tag publishes a GitHub release with a Linux x86_64 `trew`
  binary, built with `cargo auditable`, and its SHA-256.
- The reusable workflow `.github/workflows/compliance.yml` downloads that
  release, checks its SHA-256, judges the language-version rules its
  caller names with `scripts/language-version.sh`, runs `trew validate`
  and `trew report` with the results files in every folder of the
  artifact its caller names, and uploads the report as the artifact
  `compliance`.
- `scripts/language-version.sh` checks that a repository pins an exact
  language release: `rust-standards/BASE-58`,
  `typescript-standards/BASE-35`, `swift-standards/BASE-44`,
  `language-version/rust-version` and `language-version/go-version`.
  A rule reads its pin in the folder named after `=`, such as
  `typescript-standards/BASE-35=ui`, or at the root. Go passes on an
  exact `toolchain` line, or on an exact `go` line when go.mod has no
  toolchain line.
- trew's own standards.toml compares against the shared set
  `crumbkit/standards`.

- An adopted rule joins the concern group its standard names, such as
  Language version for `rust-standards/BASE-58`: its `groups` in the
  report names its standard, then `/rules/groups/language-version`, and
  the report lists each concern group that holds a rule, titled from
  crumbkit/standards' shared list. A `[[group]]` named with a shared id
  is that concern group, so the rules a results file supplies share its
  row. trew embeds the shared list and an index of each standard, which
  `scripts/refresh-standards` writes from named commits.
- `trew validate` and `trew report` warn about an adopted rule missing
  from trew's index of its standard (`trew::standards::not_indexed`),
  naming the index's commit, and about a `[[group]]` that gives a shared
  concern group another title (`trew::standards::group_title`).
  `trew validate --json` lists them in `group_warnings`.
- trew reads swift-standards adoption maps (`swift-standards/adoption/v1`).
- `trew validate` lints standards.toml (`trew/standards/v1`): its shape,
  that each adopted file exists inside the repository, that each review
  names a declared rule, and that each `[layout]` folder exists. It warns
  about a layout file past 80% of `max_words`.
- `trew list` prints each declared rule and how it is checked.
- `trew report --results <file> [--out <file>]` reads `trew/results/v1`
  files, prints one row per rule with failing rows first, and writes the
  `rules/report/v3` document that compliance-site builds its page from. A
  rule with no result takes its newest review, which goes stale after
  `max_age_days` (at most 3650). A row warns when its review is dated
  after today, and a note counts the rules that are not current by state.
- standards.toml declares `[layout]` and `[[group]]`, and `schemas/` holds
  the JSON Schemas of standards.toml, the results file and the report.
- The `trew` library reads standards.toml and results files and writes the
  report; the command line is the `trew-cli` crate. A caller can parse
  standards.toml from text, read a results document from bytes, build
  results in memory, and read every review of a rule and the adopted files.
- docs/guide.md walks a team through writing standards.toml and a script
  that writes results, with `examples/results.sh` as that script.
- trew declares its own standards.toml, whose `[layout]` keeps plans in
  docs/plans/ and ADRs in docs/adr/, as docs/layout.md describes. Its
  first three ADRs record where plans live, how ADRs are kept, and the
  docs size limit.
- trew's standards.toml declares one rule for each CI lane on main, and
  CI's `compliance` job uploads trew's own report as the artifact
  `compliance` on each push to main, written from the lanes' results by
  scripts/compliance-results.sh (ADR 4). The daily advisory check runs in
  its own workflow, advisories.yml, so that no scheduled run of ci.yml
  hides the report.
