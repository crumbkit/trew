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
The step is done when the sentence names the file, and the key or line
where a file holds the pin.

### 2. Find the group's shared standard

List the repository's groups: every repository belongs to the group of all
repositories, and to one group for each language it ships. For each group,
look for the shared standard before writing anything:

- crumbkit's standards: crumbkit/standards holds `repo-standards`, the
  rules for every repository whatever its language, and the concern groups
  every standard shares (`groups.toml`). crumbkit/rust-standards,
  crumbkit/typescript-standards and crumbkit/swift-standards hold the
  language rules. Each has an `adoption.md` and a `profiles/` folder.
- Shared rules for Python, for Ruby and for Dependabot configs are
  planned. Until one exists, pin the thing locally as step 5 says.
- Outside crumbkit, look in the organisation's own standards repositories
  first. Any standard that ships an adoption map, `profiles/` tables with
  an `ID` and a `Group` column, and the `profiles/pins.toml` or
  `profiles/limits.toml` that trew's `scripts/write-index` reads can be
  adopted the same way.

Read the profile tables of each standard you find. The step is done when
you have the rule ID that covers the pin, or have read every profile of
every group's standard and found none.

### 3. Adopt the standard

When a shared rule covers the pin:

1. Write or update the adoption map that the standard's `adoption.md`
   describes, such as `rust-standards.toml` at the root. It names the
   standard's commit and the adopted `profiles`, and a `[[binding]]` says
   where the repository meets a rule.
2. Write the standard's index from the repository's root, with the
   `scripts/write-index` of a trew checkout at the release tag you
   installed (`<trew>` below), and move it into place only when the
   script succeeds:

   ```sh
   <trew>/scripts/write-index standards=<commit> rust-standards=<commit> \
     source=crumbkit/rust-standards >/tmp/index.toml &&
     mkdir -p standards &&
     mv /tmp/index.toml standards/rust-standards.toml
   ```

3. Name both files in standards.toml:

   ```toml
   [[adopt]]
   file = "rust-standards.toml"
   index = "standards/rust-standards.toml"
   ```

The index carries the standard's version pins and word limits, so trew
judges those rules with no script. The step is done when `trew validate`
prints no `index_absent` or `not_indexed` warning and `trew list` shows
the rule.

### 4. Record where a shared rule does not fit

A repository that adopts a profile answers for every rule in it. Where a
rule does not fit, declare it in standards.toml with a reason that a
reader can check, and a link to the decision or issue where there is one:

```toml
schema = "trew/standards/v2"

[[opt_out]]                 # the rule applies, and the repository chooses not to meet it
rule = "rust-standards/LIB-7"
reason = "The crate has no published release yet, so there is no version to check against."
link = "https://github.com/acme/widgets/issues/12"

[[not_applicable]]          # the rule's subject is absent from the repository
rule = "rust-standards/BASE-24"
reason = "The code holds no secrets."
```

Both tables need `schema = "trew/standards/v2"` and trew 0.5.0 or newer;
a repository that calls trew's compliance.yml moves it to the tag v0.5.0
or newer in the same pull request. `rule` is `<standard>/<id>`, a rule of
an adopted profile that no `[[binding]]` names; `reason` holds 1 to 1,000
characters; `link` is optional and https. `trew report` lists each rule
that nothing accounts for as `not_reported`.

The compliance page shows each one, with its reason, and its Rules page
lists every opt-out in one place. To change a shared word limit for
some files only, use an `[[exception]]` with `max_words` in the adoption
map, as the standard's `adoption.md` describes.

The step is done when every rule of the adopted profiles is bound, judged
through the index, or declared with a reason, and `trew report` shows no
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
rule = "ruby-version"
file = ".ruby-version"
line = "first"
release = "x.y.z"
```

A `[[group.limit]]` declares a word limit the same way, and a `[[rule]]`
declares any other pin, with `text` saying what must hold and `check`
saying in words how it is checked. The step is done when the pin is
declared once, and a shared proposal exists for every pin that two
repositories of the group share.

### 6. Check and report

```sh
trew validate
trew report --results results.json
trew report --results results.json --out compliance.json
trew report --results results.json --gate
```

`trew validate` lints standards.toml and every file it adopts. A pin that
trew does not judge itself needs a result in a `trew/results/v1` file that
the repository's script writes; a rule with neither a result nor a review
reports `no_run`. `--gate` exits with 1 when a rule is `failing` or
`not_readable`, which is what a pull request check runs. The step is done
when `trew report` shows every pin, and none is `no_run` without a reason
you can name.

## Reference

- `trew commands list` lists every command, flag and column, and
  `trew schemas list` lists the JSON documents trew prints.
- docs/standards-toml.md in crumbkit/trew describes every key of
  standards.toml, with pins, limits, concern groups and suites in
  docs/standards-toml/.
- trew's reusable workflow `.github/workflows/compliance.yml` runs
  `trew validate` and `trew report` in CI; `gate: true` fails a pull
  request on a failing pin.
