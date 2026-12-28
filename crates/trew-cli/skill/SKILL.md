---
name: trew
description: "Pin what repositories must hold, such as a language release, a CI gate, a Dependabot config or a word budget, through one shared standard per group of repositories, adopted in standards.toml and reported by trew. Use when a repository pins something, adopts or proposes a standard, or edits standards.toml."
---

# Pinning with trew

A **pin** is a fact a repository promises to keep true: the release its
language toolchain names, the gates its CI runs, the shape of its Dependabot
config, the most words a file holds, or any rule a person can state. A
repository declares its pins in `standards.toml`. trew judges version pins
and word limits itself, takes the results that the repository's own scripts
write for every other pin, and writes a compliance report with one row per
pin. trew runs nothing that standards.toml names.

A pin is worth most when it is **shared**. Repositories with the same stack
form a **repository group**, such as every repository, every Rust
repository or every TypeScript repository. Each group keeps **one shared
standard**: a repository of rules that every member adopts, so a rule is
worded once and a change to it reaches the whole group. A local rule is
the last resort, for a pin that no group shares yet.

Two other kinds of group appear below. A **concern group**, such as
`language-version` or `testing`, lines one concern up across standards on
the compliance page. A `[[group]]` in standards.toml holds rules of the
repository's own. Neither is a repository group.

## Steps

### 1. Name the pin

Write one sentence that says what must hold and where, such as
"rust-toolchain.toml's `toolchain.channel` names an exact release".
The sentence should name the file and the setting or line that contains
the value.

### 2. Find the group's shared standard

A repository belongs to the group of all repositories, and to one group
for each language it uses: a Rust repository belongs to the Rust group,
for example. Each group can have a shared standard, which is a repository
of rules that every member of the group adopts. Look for the shared
standard of each of the repository's groups before you write anything:

- crumbkit's standards: crumbkit/standards holds `repo-standards`, the
  rules for every repository whatever its language. Its rules REPO-2 to
  REPO-5 say how Dependabot keeps a repository's dependencies current.
  trew 0.6.0 or newer judges REPO-2 and REPO-3 from
  `.github/dependabot.yml` and the files git tracks, and it judges
  REPO-4's requirement that each entry of that file whose ecosystem
  GitHub offers security updates for has one group with
  `applies-to: security-updates` and `patterns: ["*"]`. A review checks
  REPO-4's other requirement, that Dependabot alerts and Dependabot
  security updates are turned on in the repository's settings, and
  REPO-5, that a security-update pull request is merged only once the
  release it moves to has been published for at least 24 hours.
  crumbkit/standards also holds `groups.toml`. Each rule names one
  concern group, such as `dependencies`, in the Group column of its
  profile table, and `groups.toml` lists those groups. A concern group is
  a category, such as `testing`, that groups related rules from every
  standard together in reports.
  crumbkit/rust-standards, crumbkit/typescript-standards and
  crumbkit/swift-standards hold the rules for each language.
  crumbkit/ruby-standards holds the rules for Ruby; it is a draft and has
  no release yet. crumbkit/python-standards holds the rules for Python; it
  is a draft and has no release yet. Each standard has an `adoption.md`,
  which says how a repository adopts it, and a `profiles/` folder.
- Outside crumbkit, look in the organisation's own standards repositories
  first. You can adopt any standard the same way if it has an adoption
  map, `profiles/` tables with an `ID` and a `Group` column, and the
  `profiles/pins.toml` or `profiles/limits.toml` file that trew's
  `scripts/write-index` reads.

The profiles are the standard's rule files: each Markdown file in
`profiles/` holds a table of rules, and each rule has an ID, which is the
rule's name, such as `LIB-7`. `pins.toml` and `limits.toml` in
`profiles/` hold the standard's pins and word limits, not rules. Read
the profiles of each standard you find. The step is done when you have
the ID of the rule that covers the pin, or when you have checked every
profile and found no rule that covers the pin.

### 3. Adopt the standard

When a shared rule covers the pin:

1. Write or update the adoption map that the standard's `adoption.md`
   describes, such as `rust-standards.toml` at the root. It names the
   standard's commit and the adopted `profiles`, and a `[[binding]]` says
   where the repository meets a rule. Add a `[[binding]]` for the rule
   that covers the pin, because trew judges a rule's version pin or word
   limit only when a binding names that rule. Its `rule` is the rule's ID
   from step 2. A version pin's ID is also the `rule` of the `[[pin]]`
   entry in the standard's `profiles/pins.toml` whose `file` is the pinned
   file, and a word limit's ID is the `rule` of the `[[limit]]` entry in
   `profiles/limits.toml` whose `files` names the limited files. Its
   `owners` lists the files that hold the pin:

   ```toml
   [[binding]]
   rule = "BASE-58"
   owners = ["rust-toolchain.toml"]
   ```
2. The index records the adopted standard's rules, groups, version pins,
   and word limits so trew can read them from this repository. From the
   repository root, run the `write-index` script in `<trew>`, the trew
   checkout for the release you installed. Use the exact commit IDs
   specified by the standard's adoption instructions: `standards` is the
   commit of `crumbkit/standards`, and `rust-standards` is the commit of
   the `rust-standards` repository. `source` names that repository on
   GitHub.

   ```sh
   mkdir -p standards &&
     index=$(mktemp standards/index.XXXXXX) &&
     <trew>/scripts/write-index standards=<crumbkit/standards-commit> \
       rust-standards=<rust-standards-commit> \
       source=crumbkit/rust-standards >"$index" &&
     mv "$index" standards/rust-standards.toml
   ```

   The script writes to a new file in `standards/` first. `mktemp` gives
   that file a name no other run uses, so two runs at the same time never
   share it. `mv` replaces the index only if the script succeeds, so a
   failed run cannot replace the index with incomplete output. A failed
   run leaves the new file in `standards/`; delete it before you run the
   command again.
3. Name the adoption map from item 1 and the index from item 2 in an
   `[[adopt]]` table of standards.toml: `file` is the adoption map and
   `index` is the index. A new standards.toml also needs three keys, once
   at the top of the file. `schema` names the format of standards.toml
   that trew reads, which is `trew/standards/v3` from trew 0.8.0 and
   `trew/standards/v2` before it. `repository` is the
   repository's name on the compliance page, such as `acme/widgets`.
   `set` is the standards set the compliance page compares the repository
   against, which is `crumbkit/standards` for crumbkit's standards.

   ```toml
   schema = "trew/standards/v3"
   repository = "acme/widgets"
   set = "crumbkit/standards"

   [[adopt]]
   file = "rust-standards.toml"
   index = "standards/rust-standards.toml"
   ```

The index is the file that the `write-index` script wrote in item 2,
`standards/rust-standards.toml`. It holds a copy of the standard's rules,
version pins and word limits. A binding says where the repository meets
a rule, and trew judges the version pin or word limit of each rule that
a binding names by reading it from the index, so the repository needs no
script of its own for that rule. The step is done when `trew validate`
prints no `index_absent` or `not_indexed` warning and `trew list` shows
the rule.

### 4. Record where a shared rule does not fit

When you adopt a profile, account for each rule in it: show how the
repository meets it, or explain why it does not apply or is not met. A
`[[binding]]` is the entry in the adoption map that says where the
repository meets a rule. For a rule that the repository does not meet,
or that does not apply to it, add one of these tables to standards.toml.
Give a reason that a reader can check, and a link to the decision or
issue where there is one:

```toml
schema = "trew/standards/v3"

[[opt_out]]                 # the rule applies, and the repository chooses not to meet it
rule = "rust-standards/LIB-7"
reason = "The crate has no published release yet, so there is no version to check against."
link = "https://github.com/acme/widgets/issues/12"

[[not_applicable]]          # the repository has none of the thing the rule is about
rule = "rust-standards/BASE-24"
reason = "The code holds no secrets."
```

Both tables need `schema = "trew/standards/v2"` or `"trew/standards/v3"`,
and trew 0.5.0 or newer.
A repository that calls trew's compliance.yml moves it to the tag v0.5.0
or newer in the same pull request. `rule` is `<standard>/<id>`, and it
must be a rule of an adopted profile that no `[[binding]]` names.
`reason` holds 1 to 1,000 characters. `link` is optional and must be an
https address.

`trew report` shows `not_reported` for a rule when trew found neither a
binding nor an explanation for it. The compliance page shows each opt-out
and each rule that does not apply, with its reason, and its Rules page
lists every opt-out in one place.

A shared word limit applies to the files the standard names. An
`[[exception]]` with `max_words` in the adoption map changes that limit
for the files the exception names. The `adoption.md` of a standard that
sets a word limit, such as crumbkit/standards, gives the exact format of
the exception.

The step is done when every rule of the adopted profiles is named by a
`[[binding]]` or declared with a reason, and `trew report` shows no
`not_reported` rule.

### 5. Propose a shared rule, or pin locally

When no shared rule covers the pin, look at the other repositories of the
group. When two or more already pin the same thing, or will need to,
propose the rule to the group's standard: a pull request that adds the rule
to a profile table with its concern group, and its pin to
`profiles/pins.toml` or its limit to `profiles/limits.toml` when it has
one. Then adopt it as step 3 says.

Until the shared rule lands, or when only this repository pins the thing,
pin it in standards.toml. Name the `[[group]]` after the concern group the
shared rule would join, so the row stays in place when the shared rule
replaces it:

```toml
[[group]]
name = "language-version"

[[group.pin]]
rule = "terraform-version"
file = ".terraform-version"
line = "first"
release = "x.y.z"
```

A `[[group.limit]]` declares a word limit the same way, and a `[[rule]]`
declares any other pin, with `text` saying what must hold and `check`
saying in words how it is checked. The step is done when the pin is
declared once, and a shared proposal exists for every pin that two
repositories of the group share.

### 6. Report the results of CI jobs

A pin that a CI job checks, such as "the test suite passes", needs no
script to write its result. Declare the rule, or bind the shared rule,
and add a `[[job]]` to standards.toml. `name` is the job's id in the
workflow, and `judges` lists the full name of each rule and suite case
that the job's result judges:

```toml
[[rule]]
id = "tests"
text = "The test suite passes."
check = "the lane job of .github/workflows/ci.yml"

[[rule]]
id = "contract"
text = "The contract tests pass."
check = "the contract job of .github/workflows/ci.yml"

[[job]]
name = "lane"
judges = ["local/tests"]

[[job]]
name = "contract"
judges = ["local/contract"]
```

`[[job]]` needs `schema = "trew/standards/v3"` and trew 0.8.0 or newer.
`trew validate` refuses an id in `judges` that is neither a declared rule
nor a suite case (`trew::standards::unknown_rule`). It refuses an id
listed twice, a name that is not a job id, and a rule with a version pin,
a word limit, a Dependabot check or a secrets check, which trew judges
itself (`trew::standards::invalid`). It refuses two entries with one name
(`trew::standards::duplicate_id`).

The job that runs trew lists the jobs in its `needs`, runs whatever their
results are, and passes GitHub's `needs` document whole to trew's
compliance.yml at the commit of the tag v0.9.0 or of a newer one. v0.8.0
also reads `needs`, but its report lists no standard's version. This job
publishes the report, so it runs only on main, as the header of
compliance.yml shows:

```yaml
compliance:
  needs: [lane, contract]
  if: >-
    !cancelled()
    && github.event_name != 'pull_request' && github.ref == 'refs/heads/main'
  permissions:
    contents: read
  uses: crumbkit/trew/.github/workflows/compliance.yml@<commit>
  with:
    needs: ${{ toJSON(needs) }}
```

A pull request's job with `gate: true` passes the same `needs`.

The workflow runs `trew results from-jobs --needs <file>`, which turns
each job's result into a result for each id the job's `[[job]]` judges.
`success` is `pass` and `failure` is `fail`. `cancelled`, `skipped` and
`abandoned` are `not_run` with the code `trew::lanes::<result>`, such as
`trew::lanes::cancelled`. The command exits with 1, and the compliance
job fails, when the document cannot be read (`trew::jobs::unreadable`),
is not JSON, holds more than 16 MiB or is not an object whose every value
has a string `result` (`trew::jobs::invalid`), names a job that no
`[[job]]` names (`trew::jobs::unknown_job`), lacks a job that a `[[job]]`
names (`trew::jobs::missing_job`), names a job twice
(`trew::jobs::duplicate_job`) or holds an unknown result
(`trew::jobs::unknown_result`). So add the `[[job]]` in the same change
that adds a job to `needs`. A repository that wrote these results with a
script of its own, such as a copied compliance-results.sh, deletes the
script in that change.

The step is done when `trew validate` passes and every job in `needs`
has a `[[job]]`.

### 7. Check and report

```sh
trew validate
trew report --results results.json
trew report --results results.json --out compliance.json
trew report --results results.json --gate
```

`trew validate` lints standards.toml and every file it adopts. A pin that
trew does not judge itself needs a result in a `trew/results/v1` file that
the repository's script writes, or that `trew results from-jobs` writes
from the jobs of step 6; a rule with neither a result nor a review
reports `no_run`. `--gate` exits with 1 when a rule is `failing` or
`not_readable`, which is what a pull request check runs. The step is done
when `trew report --all` shows every pin, and none is `no_run` without a reason
you can name.

## Reference

- `trew commands list` prints one row for each top-level group with the
  number of commands in it, and `trew commands list --all` prints one row
  for each command; `trew commands list --all --json --full` adds each
  command's arguments, examples and columns. `trew schemas list` lists the
  JSON documents trew prints.
- docs/standards-toml.md in crumbkit/trew describes every key of
  standards.toml, with pins, limits, concern groups and suites in
  docs/standards-toml/.
- trew's reusable workflow `.github/workflows/compliance.yml` runs
  `trew validate` and `trew report` in CI; `gate: true` fails a pull
  request on a failing pin, and `needs` reports the results of CI jobs.
- docs/standards-toml/jobs.md in crumbkit/trew describes `[[job]]` and
  every refusal of `trew results from-jobs`.
