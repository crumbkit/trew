# Dependabot checks

A Dependabot check judges a repository's `.github/dependabot.yml` against
the files git tracks. A standard declares its checks and the list of
ecosystems in `profiles/dependabot.toml`, which write-index copies into the
index (`trew/index/v4`), and a repository adopts a check by binding its
rule in the adoption map. trew names no ecosystem itself (ADR 7, ADR 12).

```toml
[[dependabot]]
rule = "REPO-3"
check = "version-updates"
interval = "weekly"
cooldown_days = 7

[[ecosystem]]
name = "cargo"
files = ["Cargo.toml", "Cargo.lock"]
roots = ["Cargo.lock"]
security = true
```

| `check` | What it requires |
| --- | --- |
| `ecosystems` | Every ecosystem that a tracked file implies has an `updates` entry for the folder it implies it in. |
| `version-updates` | Every entry sets `schedule.interval` to `interval` and `cooldown.default-days` to `cooldown_days`, and has exactly one version group, whose `patterns` are `["*"]`. |
| `security-updates` | Every entry of an ecosystem with `security = true` has one group with `applies-to: security-updates` and `patterns: ["*"]`. |

An index holds at most one check of each kind, each of a rule of its
`[rules]` that has no pin and no limit.

## How files imply an ecosystem

| Key | Holds |
| --- | --- |
| `name` | The `package-ecosystem` value. |
| `files` | Names in which `*` matches any characters within a name. A name matches a file of that name in any folder. A pattern that starts with `/` matches a path from the root, and its folder is the root. |
| `roots` | When given, the folder of a matched file is its nearest folder, itself or above, that holds a file of one of these names. Otherwise it is the file's own folder. |
| `unless` | A matched file implies nothing when its own folder holds a file of one of these names. |
| `security` | True when GitHub offers security updates for the ecosystem. |

trew lists the files git tracks or would add under the adoption map's
folder. An entry covers a folder through `directory`, or through
`directories`, whose values may use `*` within a name and `**` across
folders. Folders are compared from the root, so `ui/` and `/ui` are one
folder.

## Leaving paths out

A fixture or a template can hold a file, such as `Cargo.toml`, that no
build uses. An `[[exception]]` of the adoption map with `paths` and no
`max_words` leaves each named file, and every file under each named folder,
out of the `ecosystems` check:

```toml
[[exception]]
rule = "REPO-2"
paths = ["tests/fixtures"]
reason = "Nothing builds the fixtures."
```

trew refuses it with `trew::standards::adopted_invalid` when it has no
reason, names a path twice, or names a path with `..`. An exception of a
rule without an `ecosystems` check is not read.

## States

| State | When |
| --- | --- |
| `current` | The check holds, or no file implies an ecosystem and the repository has no `.github/dependabot.yml`. |
| `failing` | An implied ecosystem or folder has no entry, or an entry breaks the check. The row names each one, up to 20. |
| `not_readable`, `trew::dependabot::unreadable` | The file is not YAML that trew reads: a tab in the indentation, a key given twice, a value of the wrong type, or anchors that expand past the parser's budget. For `ecosystems`, also a `directories` value that uses glob syntax other than `*` and `**`. |
| `not_readable`, `trew::dependabot::unlisted` | git cannot list the files, as outside a git checkout. |

trew reads `.github/dependabot.yml`, or `.github/dependabot.yaml` when it
is absent. It reads no repository setting, so a standard that asks for
Dependabot alerts and security updates checks that part by review. A
results file that gives a rule with a Dependabot check is refused with
`trew::results::duplicate_id`.

trew 0.5.0 and older refuse a `trew/index/v4` index. A repository moves
the commit it calls compliance.yml at to that of the first release with
these checks in the pull request that writes its index again.
